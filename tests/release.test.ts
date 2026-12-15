// @vitest-environment node
// scripts/release.cjs against a fake world: a throwaway checkout whose
// "GitHub" remote is a local bare repository, and `npm` / `gh` stand-ins whose
// answers live in files the tests write. Nothing here reaches a registry, a
// workflow, or the real repositories.
import { spawnSync } from 'node:child_process';
import {
  chmodSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { delimiter, join, resolve } from 'node:path';
import { afterEach, describe, expect, it } from 'vitest';
// Requiring the script must not run it: the guard at its bottom sees require.main.
import releaseScript from '../scripts/release.cjs';

const SCRIPT = resolve(process.cwd(), 'scripts/release.cjs');
const NAME = '@evangwt/xmermaid';
const VERSION = '9.9.9';
const TAG = `v${VERSION}`;
const VENDOR_SPEC = `file:vendor/evangwt-xmermaid-${VERSION}.tgz`;
const REGISTRY_TARBALL = `https://registry.npmjs.org/@evangwt/xmermaid/-/xmermaid-${VERSION}.tgz`;
const REMOTE_URL = 'https://github.com/example/xmermaid';
const STAGE_ID = '11111111-2222-3333-4444-555555555555';

const sandboxes: string[] = [];
afterEach(() => {
  for (const directory of sandboxes.splice(0)) rmSync(directory, { recursive: true, force: true });
});

interface Sandbox {
  root: string;
  renderer: string;
  live: string;
  /** What the stand-ins answer; each file is one knob. */
  state(name: string, content: string): void;
  clear(name: string): void;
  run(args: string[], overrides: Record<string, string> = {}): ReturnType<typeof spawnSync>;
  rendererGit(args: string[]): string;
  liveManifest(): { dependencies: Record<string, string> };
  calls(): Array<{ shim: string; args: string[]; cwd: string }>;
}

function sandbox(): Sandbox {
  const root = mkdtempSync(join(tmpdir(), 'xmermaid-release-'));
  sandboxes.push(root);
  const renderer = join(root, 'renderer');
  const live = join(root, 'live');
  const state = join(root, 'state');
  const bin = join(root, 'bin');
  const remotePath = join(root, 'remote.git');
  for (const directory of [join(renderer, 'dist'), live, state, bin]) mkdirSync(directory, { recursive: true });

  writeFileSync(join(renderer, 'package.json'), JSON.stringify({
    name: NAME,
    version: VERSION,
    files: ['dist'],
  }, null, 2));
  writeFileSync(join(renderer, 'README.md'), '# xmermaid\n');
  writeFileSync(join(renderer, 'LICENSE'), 'MIT\n');
  for (const file of ['index.d.ts', 'support.d.ts', 'xmermaid.esm.js', 'xmermaid.cjs', 'xmermaid_wasm_bg.wasm']) {
    writeFileSync(join(renderer, 'dist', file), 'packed\n');
  }
  git(renderer, ['init', '-b', 'main']);
  git(renderer, ['config', 'user.name', 'Release Test']);
  git(renderer, ['config', 'user.email', 'release@example.invalid']);
  git(renderer, ['add', '.']);
  git(renderer, ['commit', '-m', 'chore: first release state']);
  git(root, ['clone', '--bare', renderer, remotePath]);
  git(renderer, ['remote', 'add', 'github', REMOTE_URL]);
  // git talks to the local bare repository while reporting a GitHub URL.
  git(renderer, ['config', `url.${remotePath}.insteadOf`, REMOTE_URL]);
  git(renderer, ['push', '--quiet', 'github', 'main']);
  writeFileSync(join(renderer, 'README.md'), '# xmermaid\n\nA change the release carries.\n');
  git(renderer, ['add', '.']);
  git(renderer, ['commit', '-m', 'feat: something worth releasing']);
  writeFileSync(join(renderer, 'scratch-notes.txt'), 'never committed\n');
  for (const name of ['one.log', 'two.log']) {
    mkdirSync(join(renderer, 'local-tooling'), { recursive: true });
    writeFileSync(join(renderer, 'local-tooling', name), 'local tooling output\n');
  }

  writeFileSync(join(state, 'stage-id'), STAGE_ID);
  writeFileSync(join(live, 'package.json'), `${JSON.stringify({
    name: 'xmermaid-live',
    version: '0.0.0',
    dependencies: { [NAME]: VENDOR_SPEC },
  }, null, 2)}\n`);
  // An app on a vendored build: the lock entry holds the `file:` tarball, which
  // is how the app carries a release until it is published.
  writeFileSync(join(live, 'package-lock.json'), `${JSON.stringify({
    name: 'xmermaid-live',
    version: '0.0.0',
    lockfileVersion: 3,
    requires: true,
    packages: {
      '': { name: 'xmermaid-live', version: '0.0.0', dependencies: { [NAME]: VENDOR_SPEC } },
      [`node_modules/${NAME}`]: { version: VERSION, resolved: VENDOR_SPEC, integrity: `sha512-vendored-${VERSION}` },
    },
  }, null, 2)}\n`);
  git(live, ['init', '-b', 'main']);
  git(live, ['config', 'user.name', 'Release Test']);
  git(live, ['config', 'user.email', 'release@example.invalid']);
  git(live, ['add', '.']);
  git(live, ['commit', '-m', 'chore: app state']);

  writeShim(bin, 'npm', `
const { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } = require('node:fs');
const { execFileSync } = require('node:child_process');
const path = require('node:path');
const state = process.env.XM_SHIM_STATE;
const [command, ...rest] = process.argv.slice(2);
appendFileSync(path.join(state, 'calls.log'), JSON.stringify({ shim: 'npm', args: process.argv.slice(2), cwd: process.cwd() }) + '\\n');
const knob = name => existsSync(path.join(state, name)) ? readFileSync(path.join(state, name), 'utf8').trim() : null;
const pkg = () => JSON.parse(readFileSync('package.json', 'utf8'));
if (command === 'view') {
  const spec = rest[0];
  const version = spec.slice(spec.lastIndexOf('@') + 1);
  if (knob('published') === version) {
    if (rest[1] === 'dist.integrity') console.log(JSON.stringify('sha512-' + version));
    else console.log(process.argv.includes('--json') ? JSON.stringify(version) : version);
    process.exit(0);
  }
  if (knob('registry-down')) {
    console.error('npm error code ENOTFOUND');
    console.error('npm error getaddrinfo ENOTFOUND registry.npmjs.org');
    process.exit(1);
  }
  console.error('npm error code E404');
  console.error('npm error 404 Not Found - GET https://registry.npmjs.org/' + spec.replace('@', '/-/'));
  process.exit(1);
}
if (command === 'run' && rest[0] === 'verify:release') process.exit(Number(knob('matrix-exit') ?? 0));
if (command === 'run' && rest[0] === 'verify') process.exit(Number(knob('live-verify-exit') ?? 0));
if (command === 'audit') {
  if (knob('audit-exit')) console.log('# npm audit report\\n\\nws  8.0.0 - 8.22.2\\nSeverity: high');
  process.exit(Number(knob('audit-exit') ?? 0));
}
if (command === 'pack') {
  const destination = process.argv[process.argv.indexOf('--pack-destination') + 1];
  const files = ['package.json', 'README.md', 'LICENSE', 'dist/index.d.ts', 'dist/support.d.ts',
    'dist/xmermaid.esm.js', 'dist/xmermaid.cjs', 'dist/xmermaid_wasm_bg.wasm'].filter(file => file !== knob('pack-missing'));
  const filename = pkg().name.replace('@', '').replace('/', '-') + '-' + pkg().version + '.tgz';
  execFileSync('tar', ['-czf', path.join(destination, filename), ...files]);
  console.log(JSON.stringify([{ id: pkg().name + '@' + pkg().version, filename, files: files.map(file => ({ path: file })) }]));
  process.exit(0);
}
if (command === 'install') {
  const exact = process.argv.indexOf('--save-exact');
  const spec = exact === -1
    ? pkg().dependencies['@evangwt/xmermaid']
    : process.argv[exact + 1].slice(process.argv[exact + 1].lastIndexOf('@') + 1);
  if (!/^\\d+\\.\\d+\\.\\d+$/.test(spec) || knob('published') !== spec) {
    console.error('npm error code E404: no matching version');
    process.exit(1);
  }
  const installed = path.join('node_modules', '@evangwt', 'xmermaid');
  mkdirSync(installed, { recursive: true });
  writeFileSync(path.join(installed, 'package.json'), JSON.stringify({ name: '@evangwt/xmermaid', version: spec }));
  // As npm does: an install by name and version writes the manifest and moves
  // the lock entry to the registry, and an install with no argument leaves a
  // lock that already carries this version as it is.
  if (exact !== -1 && !knob('stale-lock')) {
    const manifest = pkg();
    manifest.dependencies['@evangwt/xmermaid'] = spec;
    writeFileSync('package.json', JSON.stringify(manifest, null, 2) + '\\n');
    const lock = JSON.parse(readFileSync('package-lock.json', 'utf8'));
    lock.packages[''].dependencies['@evangwt/xmermaid'] = spec;
    lock.packages['node_modules/@evangwt/xmermaid'] = {
      version: spec,
      resolved: 'https://registry.npmjs.org/@evangwt/xmermaid/-/xmermaid-' + spec + '.tgz',
      integrity: 'sha512-' + spec,
    };
    writeFileSync('package-lock.json', JSON.stringify(lock, null, 2) + '\\n');
  }
  console.log('added 1 package');
  process.exit(0);
}
console.error('npm stand-in: unexpected ' + process.argv.slice(2).join(' '));
process.exit(97);
`);
  writeShim(bin, 'gh', `
const { appendFileSync, existsSync, readFileSync } = require('node:fs');
const path = require('node:path');
const state = process.env.XM_SHIM_STATE;
const [command, ...rest] = process.argv.slice(2);
appendFileSync(path.join(state, 'calls.log'), JSON.stringify({ shim: 'gh', args: process.argv.slice(2), cwd: process.cwd() }) + '\\n');
const knob = name => existsSync(path.join(state, name)) ? readFileSync(path.join(state, name), 'utf8').trim() : null;
if (command === 'auth' && rest[0] === 'status') process.exit(knob('gh-logged-out') ? 1 : 0);
if (command === 'run' && rest[0] === 'list') {
  const head = require('node:child_process').execSync('git rev-parse HEAD', { encoding: 'utf8' }).trim();
  // A tag that was pushed before leaves an earlier run under the same name,
  // and the list does not promise an order.
  const runs = [];
  if (knob('run-tag') && knob('stale-run')) runs.push({ databaseId: 1111, headBranch: knob('run-tag'), headSha: '1'.repeat(40) });
  if (knob('run-tag')) runs.push({ databaseId: 4242, headBranch: knob('run-tag'), headSha: head });
  console.log(JSON.stringify(runs));
  process.exit(0);
}
if (command === 'run' && rest[0] === 'watch') process.exit(Number(knob('watch-exit') ?? 0));
if (command === 'run' && rest[0] === 'view') {
  // The tail of a real staging step's log.
  if (knob('stage-id')) console.log('publish\t2026-10-06T15:03:54.6947336Z + @evangwt/xmermaid@9.9.9 (staged with id ' + knob('stage-id') + ')');
  process.exit(0);
}
console.error('gh stand-in: unexpected ' + process.argv.slice(2).join(' '));
process.exit(97);
`);

  const run = (args: string[], overrides: Record<string, string> = {}) => spawnSync(process.execPath, [SCRIPT, ...args], {
    cwd: renderer,
    encoding: 'utf8',
    timeout: 60_000,
    env: {
      ...process.env,
      PATH: `${bin}${delimiter}${process.env.PATH}`,
      XM_SHIM_STATE: state,
      // Test repositories only expose the local github fixture; do not inherit
      // the caller's real release remote or custom workflow.
      XMERMAID_RELEASE_REMOTE: 'github',
      XMERMAID_RELEASE_WORKFLOW: 'publish-npm.yml',
      XMERMAID_RELEASE_DIR: renderer,
      XMERMAID_LIVE_DIR: live,
      XMERMAID_RELEASE_RUN_WAIT_MS: '0',
      GIT_TERMINAL_PROMPT: '0',
      GIT_AUTHOR_NAME: 'Release Test',
      GIT_AUTHOR_EMAIL: 'release@example.invalid',
      GIT_COMMITTER_NAME: 'Release Test',
      GIT_COMMITTER_EMAIL: 'release@example.invalid',
      ...overrides,
    },
  });

  return {
    root,
    renderer,
    live,
    state: (name, content) => writeFileSync(join(state, name), content),
    clear: name => rmSync(join(state, name), { force: true }),
    run,
    rendererGit: args => git(renderer, args).stdout.trim(),
    liveManifest: () => JSON.parse(readFileSync(join(live, 'package.json'), 'utf8')),
    calls: () => {
      try {
        return readFileSync(join(state, 'calls.log'), 'utf8').split('\n').filter(Boolean).map(line => JSON.parse(line));
      } catch {
        return [];
      }
    },
  };
}

const outputOf = (result: ReturnType<typeof spawnSync>) => `${result.stdout}\n${result.stderr}`;

function git(cwd: string, args: string[]) {
  const result = spawnSync('git', args, {
    cwd,
    encoding: 'utf8',
    env: {
      ...process.env,
      GIT_TERMINAL_PROMPT: '0',
      GIT_AUTHOR_NAME: 'Release Test',
      GIT_AUTHOR_EMAIL: 'release@example.invalid',
      GIT_COMMITTER_NAME: 'Release Test',
      GIT_COMMITTER_EMAIL: 'release@example.invalid',
    },
  });
  if (result.status !== 0) throw new Error(`git ${args.join(' ')} failed: ${result.stderr}`);
  return result;
}

function writeShim(bin: string, name: string, source: string) {
  const file = join(bin, name);
  writeFileSync(file, `#!/usr/bin/env node\n${source}`);
  chmodSync(file, 0o755);
}

describe('release script', () => {
  it('--check previews a healthy release and changes nothing', () => {
    const box = sandbox();
    const head = box.rendererGit(['rev-parse', 'HEAD']);

    const result = box.run(['--check']);
    const output = outputOf(result);

    expect(result.status, output).toBe(0);
    expect(output).toContain(`Release preflight for ${NAME} ${VERSION} (${TAG})`);
    expect(output).toContain('[PASS] tracked files have no uncommitted changes');
    expect(output).toContain('[PASS] github/main has nothing to rebase onto: 1 commit to push');
    expect(output).toContain(`[PASS] tag ${TAG} does not exist yet`);
    expect(output).toContain(`[PASS] ${NAME}@${VERSION} is not on the registry yet`);
    expect(output).toContain('[PASS] npm audit finds no high-severity advisory, as the publish workflow requires');
    expect(output).toContain('[PASS] release matrix (npm run verify:release) passes');
    expect(output).toContain('[PASS] the packed tarball carries every required file');
    expect(output).toContain(
      '[WARN] untracked files are not part of the release unless committed: \n    local-tooling/\n    scratch-notes.txt',
    );
    expect(output).not.toContain('[FAIL]');
    expect(output).toContain(`1. git tag -a ${TAG} -m "${NAME} ${VERSION}"`);
    expect(output).toContain(`2. git push github ${TAG}`);
    expect(output).toContain('3. git push github main');
    expect(output).toContain('5. a maintainer approves the staged package with 2FA: npm stage approve <stage-id>');
    expect(output).toContain('Tarball: evangwt-xmermaid-9.9.9.tgz');
    expect(output).toMatch(/sha256 [0-9a-f]{64}/);

    expect(box.rendererGit(['rev-parse', 'HEAD'])).toBe(head);
    expect(box.rendererGit(['tag', '-l'])).toBe('');
    expect(box.rendererGit(['ls-remote', '--tags', 'github'])).toBe('');
    expect(box.rendererGit(['rev-list', '--count', 'github/main..HEAD'])).toBe('1');
  });

  it.each([
    ['uncommitted changes', 'tracked files have no uncommitted changes', (box: Sandbox) => {
      writeFileSync(join(box.renderer, 'README.md'), 'edited\n');
    }],
    ['a version already on the registry', `${NAME}@${VERSION} is not on the registry yet: it is already published`, (box: Sandbox) => {
      box.state('published', VERSION);
    }],
    ['a registry that cannot be asked', `${NAME}@${VERSION} is not on the registry yet: the registry could not be asked: npm error code ENOTFOUND`, (box: Sandbox) => {
      box.state('registry-down', '1');
    }],
    ['a dependency tree the audit refuses', 'npm audit finds no high-severity advisory, as the publish workflow requires: # npm audit report\n\nws  8.0.0 - 8.22.2\nSeverity: high', (box: Sandbox) => {
      box.state('audit-exit', '1');
    }],
    ['a failing release matrix', 'release matrix (npm run verify:release) passes', (box: Sandbox) => {
      box.state('matrix-exit', '1');
    }],
    ['a tarball without a required file', `the packed tarball carries every required file: evangwt-xmermaid-${VERSION}.tgz is missing: dist/support.d.ts`, (box: Sandbox) => {
      box.state('pack-missing', 'dist/support.d.ts');
    }],
    ['a GitHub CLI without a session', 'GitHub CLI is signed in, to follow the workflow', (box: Sandbox) => {
      box.state('gh-logged-out', '1');
    }],
  ])('stops the release on %s', (_label, failure, arrange) => {
    const box = sandbox();
    arrange(box);

    const result = box.run([]);
    const output = outputOf(result);

    expect(result.status, output).toBe(1);
    expect(output).toContain(`[FAIL] ${failure}`);
    expect(output).toContain('Release stopped: fix the checks marked FAIL above.');
    // Nothing was written anywhere.
    expect(box.rendererGit(['tag', '-l'])).toBe('');
    expect(box.rendererGit(['ls-remote', '--tags', 'github'])).toBe('');
    expect(box.rendererGit(['rev-list', '--count', 'github/main..HEAD'])).toBe('1');
  });

  it('stops the release on a tag the remote already has, without importing it', () => {
    const box = sandbox();
    const head = box.rendererGit(['rev-parse', 'HEAD']);
    box.rendererGit(['push', '--quiet', 'github', `${head}:refs/tags/${TAG}`]);

    const result = box.run([]);
    const output = outputOf(result);

    expect(result.status, output).toBe(1);
    expect(output).toContain(`[FAIL] tag ${TAG} does not exist yet: it already exists on github`);
    expect(box.rendererGit(['tag', '-l'])).toBe('');
    expect(box.rendererGit(['ls-remote', '--tags', 'github'])).toBe(`${head}\trefs/tags/${TAG}`);
    expect(box.rendererGit(['rev-list', '--count', 'github/main..HEAD'])).toBe('1');
  });

  it('stops the release when the remote has commits this checkout lacks', () => {
    const box = sandbox();
    const other = join(box.root, 'other');
    git(box.root, ['clone', '--quiet', join(box.root, 'remote.git'), other]);
    git(other, ['config', 'user.name', 'Release Test']);
    git(other, ['config', 'user.email', 'release@example.invalid']);
    writeFileSync(join(other, 'from-elsewhere.txt'), 'committed elsewhere\n');
    git(other, ['add', '.']);
    git(other, ['commit', '-m', 'fix: made elsewhere']);
    git(other, ['push', '--quiet', 'origin', 'main']);

    const result = box.run([]);
    const output = outputOf(result);

    expect(result.status, output).toBe(1);
    expect(output).toContain('[FAIL] github/main has nothing to rebase onto: 1 commit ahead of this checkout');
    expect(box.rendererGit(['tag', '-l'])).toBe('');
  });

  it('tags, pushes, follows the workflow, and hands over the one step that needs a maintainer', () => {
    const box = sandbox();
    rmSync(join(box.renderer, 'scratch-notes.txt'), { force: true });
    rmSync(join(box.renderer, 'local-tooling'), { recursive: true, force: true });
    box.state('run-tag', TAG);
    const head = box.rendererGit(['rev-parse', 'HEAD']);

    const result = box.run([]);
    const output = outputOf(result);

    expect(result.status, output).toBe(0);
    expect(output).toContain(`Pushed ${TAG}.`);
    expect(output).not.toContain('[WARN]');
    expect(output).toContain('https://github.com/example/xmermaid/actions/runs/4242');
    expect(output).toContain(`${NAME}@${VERSION} is staged on npm. One step needs a maintainer:`);
    expect(output).toContain(`npm stage approve ${STAGE_ID}      (2FA)`);
    expect(output).not.toContain('<stage-id>');
    expect(output).toContain('node scripts/release.cjs --app');
    expect(box.calls().filter(call => call.shim === 'gh' && call.args[1] === 'view')).toHaveLength(1);

    expect(box.rendererGit(['cat-file', '-t', TAG])).toBe('tag');
    expect(box.rendererGit(['tag', '-l', '-n1', TAG])).toContain(`${NAME} ${VERSION}`);
    expect(box.rendererGit(['ls-remote', 'github', 'main']).split('\t')[0]).toBe(head);
    expect(box.rendererGit(['ls-remote', '--tags', 'github'])).toContain(`refs/tags/${TAG}`);
    expect(box.calls().filter(call => call.shim === 'gh' && call.args[1] === 'watch')).toHaveLength(1);
  });

  it('follows the run of the tagged commit, not an earlier run of the same tag name', () => {
    // A tag pushed again leaves the first run behind under its name, and that
    // run may be listed first.
    const box = sandbox();
    box.state('run-tag', TAG);
    box.state('stale-run', '1');

    const result = box.run([]);
    const output = outputOf(result);

    expect(result.status, output).toBe(0);
    expect(output).toContain('https://github.com/example/xmermaid/actions/runs/4242');
    expect(output).not.toContain('runs/1111');
    expect(box.calls().filter(call => call.shim === 'gh' && call.args[1] === 'watch').map(call => call.args[2]))
      .toEqual(['4242']);
  });

  it('pushes the tag before the branch, so a refused branch push leaves the release under way', () => {
    const box = sandbox();
    rmSync(join(box.renderer, 'scratch-notes.txt'), { force: true });
    rmSync(join(box.renderer, 'local-tooling'), { recursive: true, force: true });
    box.state('run-tag', TAG);
    const mainBefore = box.rendererGit(['ls-remote', 'github', 'main']).split('\t')[0];
    // The bare repository refuses updates of main; a dry run cannot see that.
    const hooks = join(box.root, 'remote.git', 'hooks');
    mkdirSync(hooks, { recursive: true });
    writeFileSync(join(hooks, 'update'), '#!/bin/sh\n[ "$1" = "refs/heads/main" ] && exit 1\nexit 0\n');
    chmodSync(join(hooks, 'update'), 0o755);

    const result = box.run([]);
    const output = outputOf(result);

    expect(result.status, output).toBe(1);
    expect(output).toContain(`${TAG} is pushed and the release is under way; main is not. Push it with:`);
    expect(output).toContain('git push github main');
    expect(output).toContain(`${NAME}@${VERSION} is staged on npm.`);
    expect(box.rendererGit(['ls-remote', '--tags', 'github'])).toContain(`refs/tags/${TAG}`);
    expect(box.rendererGit(['ls-remote', 'github', 'main']).split('\t')[0]).toBe(mainBefore);
  });

  it('falls back to listing the stages when the log holds no stage id', () => {
    const box = sandbox();
    rmSync(join(box.renderer, 'scratch-notes.txt'), { force: true });
    rmSync(join(box.renderer, 'local-tooling'), { recursive: true, force: true });
    box.state('run-tag', TAG);
    box.clear('stage-id');

    const result = box.run([]);
    const output = outputOf(result);

    expect(result.status, output).toBe(0);
    expect(output).toContain('npm stage list, then: npm stage approve <stage-id>      (2FA)');
  });

  it('reports a failed workflow run and keeps the pushed tag for a rerun', () => {
    const box = sandbox();
    box.state('run-tag', TAG);
    box.state('watch-exit', '1');

    const result = box.run([]);
    const output = outputOf(result);

    expect(result.status, output).toBe(1);
    expect(output).toContain('Workflow run 4242 did not succeed.');
    expect(output).toContain('gh run rerun 4242 --repo example/xmermaid');
    expect(output).not.toContain('is staged on npm');
    expect(box.rendererGit(['ls-remote', '--tags', 'github'])).toContain(`refs/tags/${TAG}`);
  });

  it('reports a workflow run that never appears', () => {
    const box = sandbox();

    const result = box.run([]);
    const output = outputOf(result);

    expect(result.status, output).toBe(1);
    expect(output).toContain(`No run of publish-npm.yml appeared for ${TAG} on example/xmermaid`);
    expect(output).toContain('the tag is already pushed');
  });

  it('--app refuses before the version is public and leaves the app alone', () => {
    const box = sandbox();

    const result = box.run(['--app']);
    const output = outputOf(result);

    expect(result.status, output).toBe(1);
    expect(output).toContain(`${NAME}@${VERSION} is not on the registry yet. Approve the staged package first.`);
    expect(box.liveManifest().dependencies[NAME]).toBe(`file:vendor/evangwt-xmermaid-${VERSION}.tgz`);
    expect(box.calls()).toHaveLength(1);
  });

  it('--app pins the published version, installs it, and runs the app verification', () => {
    const box = sandbox();
    box.state('published', VERSION);

    const result = box.run(['--app']);
    const output = outputOf(result);

    expect(result.status, output).toBe(0);
    expect(box.liveManifest().dependencies[NAME]).toBe(VERSION);
    const installed = JSON.parse(readFileSync(join(box.live, 'node_modules', '@evangwt', 'xmermaid', 'package.json'), 'utf8'));
    expect(installed).toMatchObject({ name: NAME, version: VERSION });
    // The lock follows the manifest, though the app already held this version
    // as a vendored tarball.
    expect(JSON.parse(readFileSync(join(box.live, 'package-lock.json'), 'utf8')).packages[`node_modules/${NAME}`])
      .toEqual({ version: VERSION, resolved: REGISTRY_TARBALL, integrity: `sha512-${VERSION}` });
    const commands = box.calls().map(call => `${call.shim} ${call.args.join(' ')}`);
    expect(commands).toContain(`npm install --save-exact ${NAME}@${VERSION} --registry=https://registry.npmjs.org --no-audit --no-fund`);
    expect(commands).toContain('npm run verify');
    expect(box.calls().filter(call => call.args.join(' ').startsWith('install') || call.args.join(' ') === 'run verify')
      .every(call => call.cwd === realpathSync(box.live))).toBe(true);
    expect(output).toContain(`Ready to commit, for example:`);
    expect(output).toContain(`chore: pin ${NAME} ${VERSION} from the registry`);
  });

  it('--app refuses a lock that still points at the vendored tarball', () => {
    // The app's contract tests read its lock; a pin that only looks like one
    // must not be reported as done.
    const box = sandbox();
    box.state('published', VERSION);
    box.state('stale-lock', '1');

    const result = box.run(['--app']);
    const output = outputOf(result);

    expect(result.status, output).toBe(1);
    expect(output).toContain(`package-lock.json does not lock ${NAME}@${VERSION} to the published tarball:`);
    expect(output).toContain(`resolved   ${VENDOR_SPEC}   (expected ${REGISTRY_TARBALL})`);
    expect(output).toContain(`integrity  sha512-vendored-${VERSION}   (expected sha512-${VERSION})`);
    expect(box.calls().filter(call => call.shim === 'npm' && call.args.join(' ') === 'run verify')).toHaveLength(0);
    expect(output).not.toContain('Ready to commit');
  });

  it('--app refuses an app checkout with uncommitted changes', () => {
    const box = sandbox();
    box.state('published', VERSION);
    writeFileSync(join(box.live, 'package.json'), readFileSync(join(box.live, 'package.json'), 'utf8').replace('0.0.0', '0.0.1'));

    const result = box.run(['--app']);
    const output = outputOf(result);

    expect(result.status, output).toBe(1);
    expect(output).toContain('xmermaid-live has uncommitted changes; commit them first so the pin is its own change:');
    expect(box.liveManifest().dependencies[NAME]).toBe(`file:vendor/evangwt-xmermaid-${VERSION}.tgz`);
  });

  it('--app fails when the app verification fails', () => {
    const box = sandbox();
    box.state('published', VERSION);
    box.state('live-verify-exit', '1');

    const result = box.run(['--app']);
    const output = outputOf(result);

    expect(result.status, output).toBe(1);
    expect(box.liveManifest().dependencies[NAME]).toBe(VERSION);
    expect(output).not.toContain('Ready to commit');
  });

  it('checks the tarball against the files the release checklist names', () => {
    const checklist = readFileSync(resolve(process.cwd(), 'docs/production-release-checklist.md'), 'utf8');
    for (const file of releaseScript.REQUIRED_FILES) {
      expect(checklist, `the checklist must name ${file}`).toContain(`\`${file}\``);
    }
  });

  it('rejects an unknown flag', () => {
    const box = sandbox();
    const result = box.run(['--force']);
    expect(result.status).toBe(1);
    expect(outputOf(result)).toContain('Unknown argument: --force');
  });
});

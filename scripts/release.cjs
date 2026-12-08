#!/usr/bin/env node

// Releases @evangwt/xmermaid along the path docs/production-release-checklist.md
// prescribes, in one command:
//
//   node scripts/release.cjs --check   read-only: verify everything short of writing
//   node scripts/release.cjs           tag, push, and follow the staging workflow
//   node scripts/release.cjs --app     after approval: pin xmermaid-live to the
//                                      published version and verify it
//
// Publishing itself stays where it needs a human: the tag starts the GitHub
// Actions workflow that stages the package, and a maintainer approves it with
// 2FA. This script never publishes from the working machine.

const { spawn } = require('node:child_process');
const { createHash } = require('node:crypto');
const {
  existsSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} = require('node:fs');
const { tmpdir } = require('node:os');
const { join, resolve } = require('node:path');

const BRANCH = 'main';
// The registry the publish workflow audits the dependency tree against.
const REGISTRY = 'https://registry.npmjs.org';
const AUDIT_ARGS = ['audit', '--audit-level=high', `--registry=${REGISTRY}`];

// Where the registry keeps a version's tarball.
function registryTarball(name, version) {
  const match = /^(?:@([^/]+)\/)?(.+)$/.exec(name);
  return `${REGISTRY}/${match[1] ? `@${match[1]}/` : ''}${match[2]}/-/${match[2]}-${version}.tgz`;
}

// docs/production-release-checklist.md, "Package Requirements".
const REQUIRED_FILES = [
  'dist/index.d.ts',
  'dist/support.d.ts',
  'dist/xmermaid.esm.js',
  'dist/xmermaid.cjs',
  'dist/xmermaid_wasm_bg.wasm',
  'README.md',
  'LICENSE',
  'package.json',
];

function parseArgs(argv) {
  const args = { check: false, app: false };
  for (const arg of argv) {
    if (arg === '--check') args.check = true;
    else if (arg === '--app') args.app = true;
    else if (arg === '--help' || arg === '-h') {
      printHelp();
      process.exit(0);
    } else {
      throw new Error(`Unknown argument: ${arg}`);
    }
  }
  if (args.check && args.app) throw new Error('--check and --app cannot be combined.');
  return args;
}

function printHelp() {
  console.log([
    'Usage: node scripts/release.cjs [--check | --app]',
    '',
    '  (no flag)  run the preflight, then tag the release, push it, and follow',
    '             the GitHub Actions workflow that stages the package on npm',
    '  --check    run the preflight and print the plan; changes nothing',
    '  --app      pin xmermaid-live to the published version and verify it',
    '',
    'Environment:',
    '  XMERMAID_RELEASE_REMOTE       git remote to push to (default: github)',
    '  XMERMAID_RELEASE_WORKFLOW     workflow file that publishes (default: publish-npm.yml)',
    '  XMERMAID_RELEASE_DIR          checkout to release (default: this repository)',
    '  XMERMAID_RELEASE_RUN_WAIT_MS  how long to wait for the workflow run to appear',
    '                                (default: 180000)',
    '  XMERMAID_LIVE_DIR             xmermaid-live checkout (default: ../xmermaid-live)',
  ].join('\n'));
}

function run(command, args, options = {}) {
  return new Promise((resolveRun) => {
    const child = spawn(command, args, {
      cwd: options.cwd,
      env: options.env ?? process.env,
      stdio: options.inherit ? 'inherit' : ['ignore', 'pipe', 'pipe'],
    });
    let stdout = '';
    let stderr = '';
    if (!options.inherit) {
      child.stdout.on('data', chunk => { stdout += chunk; });
      child.stderr.on('data', chunk => { stderr += chunk; });
    }
    child.on('error', (error) => {
      resolveRun({ status: null, stdout, stderr: `${stderr}${error.message}` });
    });
    child.on('close', status => resolveRun({ status: status ?? 1, stdout, stderr }));
  });
}

// stdout of a command that has to succeed; anything else throws with its output.
async function capture(command, args, options = {}) {
  const result = await run(command, args, options);
  if (result.status !== 0) {
    throw new Error(
      `${command} ${args.join(' ')} failed (${result.status}): ${(result.stderr || result.stdout).trim()}`,
    );
  }
  return result.stdout.trim();
}

const git = (args, cwd) => capture('git', args, { cwd });
const sleep = ms => new Promise(resolveSleep => setTimeout(resolveSleep, ms));

function readPackage(directory) {
  return JSON.parse(readFileSync(join(directory, 'package.json'), 'utf8'));
}

// Everything that must hold before anything is written. Each check reports
// whether it passed and what it saw, so `--check` reads as a preview.
async function preflight(context) {
  const { repo, remote } = context;
  const pkg = readPackage(repo);
  const version = String(pkg.version);
  const tag = `v${version}`;
  const checks = [];
  const check = (label, passed, detail = '', warning = false) => checks.push({ label, passed, detail, warning });

  const status = await git(['status', '--porcelain', '--untracked-files=no'], repo);
  check('tracked files have no uncommitted changes', status === '', status);
  // `git status` lists a wholly untracked directory as one entry, so local
  // tooling stays one line while a new file inside a tracked directory shows
  // by name.
  const untracked = (await git(['status', '--porcelain', '--untracked-files=normal'], repo))
    .split('\n')
    .filter(line => line.startsWith('?? '))
    .map(line => line.slice(3));
  if (untracked.length > 0) {
    check('untracked files are not part of the release unless committed', true, `\n    ${untracked.join('\n    ')}`, true);
  }

  const branch = await git(['rev-parse', '--abbrev-ref', 'HEAD'], repo);
  check(`branch is ${BRANCH}`, branch === BRANCH, branch === BRANCH ? '' : `on ${branch}`);

  // The configured URL, before any url.<base>.insteadOf rewriting.
  const remoteUrl = await git(['config', '--get', `remote.${remote}.url`], repo);
  // Refreshes the remote-tracking branch only: a preview must not import tags.
  await git(['fetch', '--no-tags', remote], repo);
  const ahead = Number(await git(['rev-list', '--count', `${remote}/${BRANCH}..HEAD`], repo));
  const behind = Number(await git(['rev-list', '--count', `HEAD..${remote}/${BRANCH}`], repo));
  check(
    `${remote}/${BRANCH} has nothing to rebase onto`,
    behind === 0,
    behind === 0
      ? `${ahead} commit${ahead === 1 ? '' : 's'} to push`
      : `${behind} commit${behind === 1 ? '' : 's'} ahead of this checkout`,
  );

  const pushProbe = await run('git', ['push', '--dry-run', remote, BRANCH], {
    cwd: repo,
    env: { ...process.env, GIT_TERMINAL_PROMPT: '0' },
  });
  check(
    `push to ${remote} is accepted`,
    pushProbe.status === 0,
    pushProbe.status === 0 ? '' : (pushProbe.stderr || pushProbe.stdout).trim(),
  );

  const head = await git(['rev-parse', 'HEAD'], repo);
  const localTag = await git(['tag', '-l', tag], repo);
  const remoteTag = await git(['ls-remote', '--tags', remote, `refs/tags/${tag}`], repo);
  check(
    `tag ${tag} does not exist yet`,
    localTag === '' && remoteTag === '',
    localTag !== '' ? 'it already exists' : remoteTag !== '' ? `it already exists on ${remote}` : '',
  );

  // Only E404 counts as "not published"; any other failure means the registry
  // could not be asked.
  const registry = await run('npm', ['view', `${pkg.name}@${version}`, 'version', '--json'], { cwd: repo });
  const notFound = registry.status !== 0 && /E404/.test(registry.stderr);
  check(
    `${pkg.name}@${version} is not on the registry yet`,
    notFound,
    registry.status === 0
      ? 'it is already published'
      : notFound ? '' : `the registry could not be asked: ${registry.stderr.trim()}`,
  );

  // The publish workflow stops on a high-severity advisory. Ask the same
  // question here, while nothing has been pushed.
  const audit = await run('npm', AUDIT_ARGS, { cwd: repo });
  check(
    'npm audit finds no high-severity advisory, as the publish workflow requires',
    audit.status === 0,
    audit.status === 0 ? '' : (audit.stdout || audit.stderr).trim(),
  );

  const ghAuth = await run('gh', ['auth', 'status'], { cwd: repo });
  check('GitHub CLI is signed in, to follow the workflow', ghAuth.status === 0, '');

  const matrix = await run('npm', ['run', 'verify:release'], { cwd: repo, inherit: true });
  check('release matrix (npm run verify:release) passes', matrix.status === 0, '');

  const pack = await inspectPack(repo);
  check(
    'the packed tarball carries every required file',
    pack.missing.length === 0,
    pack.missing.length === 0
      ? `\n    ${pack.filename}  ${(pack.bytes / 1024).toFixed(0)} kB  sha256 ${pack.sha256}`
      : `${pack.filename} is missing: ${pack.missing.join(', ')}`,
  );

  return {
    repo,
    name: pkg.name,
    version,
    tag,
    head,
    remote,
    workflow: context.workflow,
    remoteUrl,
    workflowSlug: slugOf(remoteUrl),
    checks,
    pack,
  };
}

// Packs into a temporary directory so the preview reads the real tarball
// without leaving anything in the checkout.
async function inspectPack(repo) {
  const directory = mkdtempSync(join(tmpdir(), 'xmermaid-release-'));
  try {
    const [summary] = JSON.parse(
      await capture('npm', ['pack', '--json', '--pack-destination', directory], { cwd: repo }),
    );
    const bytes = readFileSync(join(directory, summary.filename));
    const paths = new Set(summary.files.map(entry => entry.path));
    return {
      filename: summary.filename,
      bytes: bytes.byteLength,
      sha256: createHash('sha256').update(bytes).digest('hex'),
      missing: REQUIRED_FILES.filter(path => !paths.has(path)),
    };
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

// https://github.com/owner/repo(.git) or git@github.com:owner/repo.git -> owner/repo
function slugOf(remoteUrl) {
  const match = /github\.com[/:]([^/]+)\/([^/]+?)(?:\.git)?\/?$/.exec(remoteUrl);
  if (!match) throw new Error(`Cannot read a GitHub repository from the remote URL: ${remoteUrl}`);
  return `${match[1]}/${match[2]}`;
}

function printPreflight(report) {
  console.log(`Release preflight for ${report.name} ${report.version} (${report.tag})`);
  for (const entry of report.checks) {
    const marker = entry.passed ? (entry.warning ? 'WARN' : 'PASS') : 'FAIL';
    console.log(`[${marker}] ${entry.label}${entry.detail ? `: ${entry.detail}` : ''}`);
  }
}

function printPlan(report) {
  console.log('');
  console.log('Plan:');
  console.log(`  1. git tag -a ${report.tag} -m "${report.name} ${report.version}"`);
  console.log(`  2. git push ${report.remote} ${report.tag}`);
  console.log(`  3. git push ${report.remote} ${BRANCH}`);
  console.log(`  4. GitHub Actions (${report.workflowSlug}, ${report.workflow}) reruns the release matrix`);
  console.log(`     and stages ${report.name}@${report.version} on npm`);
  console.log('  5. a maintainer approves the staged package with 2FA: npm stage approve <stage-id>');
  console.log('  6. node scripts/release.cjs --app pins xmermaid-live to the published version and verifies it');
  console.log('');
  console.log(`Tarball: ${report.pack.filename} (${(report.pack.bytes / 1024).toFixed(0)} kB), sha256 ${report.pack.sha256}`);
}

async function release(context) {
  const { repo, remote } = context;
  const report = await preflight(context);
  printPreflight(report);
  if (!report.checks.every(entry => entry.passed)) {
    console.error('\nRelease stopped: fix the checks marked FAIL above.');
    return 1;
  }

  await git(['tag', '-a', report.tag, '-m', `${report.name} ${report.version}`], repo);
  // The tag is what starts the release, so it goes first: should the second
  // push fail, the release is under way and only the branch is behind.
  const tagPushed = await run('git', ['push', remote, report.tag], { cwd: repo, inherit: true });
  if (tagPushed.status !== 0) return 1;
  const branchPushed = await run('git', ['push', remote, BRANCH], { cwd: repo, inherit: true });
  if (branchPushed.status !== 0) {
    console.error(`\n${report.tag} is pushed and the release is under way; ${BRANCH} is not. Push it with:`);
    console.error(`  git push ${remote} ${BRANCH}`);
  }
  console.log(`\nPushed ${report.tag}. Waiting for GitHub Actions to stage the package...`);

  const runId = await findRun(report);
  if (runId === null) {
    console.error(`No run of ${report.workflow} appeared for ${report.tag} on ${report.workflowSlug} within 3 minutes.`);
    console.error(`Look at https://github.com/${report.workflowSlug}/actions/workflows/${report.workflow}: the tag is already pushed.`);
    return 1;
  }
  console.log(`https://github.com/${report.workflowSlug}/actions/runs/${runId}`);
  const watched = await run('gh', [
    'run', 'watch', String(runId), '--repo', report.workflowSlug, '--exit-status', '--interval', '15',
  ], { cwd: repo, inherit: true });
  if (watched.status !== 0) {
    console.error(`\nWorkflow run ${runId} did not succeed. Read its log, or rerun it with:`);
    console.error(`  gh run rerun ${runId} --repo ${report.workflowSlug}`);
    return 1;
  }

  const stage = await stagedId(report, runId);
  console.log('');
  console.log(`${report.name}@${report.version} is staged on npm. One step needs a maintainer:`);
  console.log(stage
    ? `  npm stage approve ${stage}      (2FA)`
    : '  npm stage list, then: npm stage approve <stage-id>      (2FA)');
  console.log('');
  console.log('Then pin the app to the published version:');
  console.log('  node scripts/release.cjs --app');
  return branchPushed.status === 0 ? 0 : 1;
}

// The workflow run a tag push started shows the tag as its head branch. A tag
// that was pushed before leaves an earlier run under the same name, so the
// run is the one whose head is the commit the tag points at. It can take a
// moment to appear.
async function findRun(report) {
  const waitMs = Number(process.env.XMERMAID_RELEASE_RUN_WAIT_MS ?? 180_000);
  for (let waited = 0; waited <= waitMs; waited += 5000) {
    const runs = JSON.parse(await capture('gh', [
      'run', 'list', '--repo', report.workflowSlug, '--workflow', report.workflow,
      '--event', 'push', '--limit', '20', '--json', 'databaseId,headBranch,headSha',
    ], { cwd: report.repo }));
    const matching = runs.find(entry => entry.headBranch === report.tag && entry.headSha === report.head);
    if (matching) return matching.databaseId;
    if (waited + 5000 <= waitMs) await sleep(5000);
  }
  return null;
}

// The workflow log ends with "<name>@<version> (staged with id <uuid>)".
async function stagedId(report, runId) {
  const log = await run('gh', ['run', 'view', String(runId), '--repo', report.workflowSlug, '--log'], { cwd: report.repo });
  if (log.status !== 0) return null;
  return /\(staged with id ([0-9a-f-]{36})\)/.exec(log.stdout)?.[1] ?? null;
}

async function pinApp(context) {
  const { repo, liveDir } = context;
  const pkg = readPackage(repo);
  const version = String(pkg.version);
  const spec = `${pkg.name}@${version}`;
  const published = await run('npm', ['view', spec, 'version'], { cwd: repo });
  if (published.status === 0 && published.stdout.trim() !== version) {
    console.error(`The registry answers ${published.stdout.trim()} for ${spec}.`);
    return 1;
  }
  if (published.status !== 0) {
    console.error(
      /E404/.test(published.stderr)
        ? `${spec} is not on the registry yet. Approve the staged package first.`
        : `The registry could not be asked: ${published.stderr.trim()}`,
    );
    return 1;
  }
  if (!existsSync(join(liveDir, 'package.json'))) {
    console.error(`xmermaid-live was not found at ${liveDir} (set XMERMAID_LIVE_DIR).`);
    return 1;
  }
  const status = await git(['status', '--porcelain', '--untracked-files=no'], liveDir);
  if (status !== '') {
    console.error(`xmermaid-live has uncommitted changes; commit them first so the pin is its own change:\n${status}`);
    return 1;
  }
  const integrity = JSON.parse(await capture(
    'npm', ['view', spec, 'dist.integrity', '--json', `--registry=${REGISTRY}`], { cwd: repo },
  ));

  console.log(`Pinning ${pkg.name} to ${version} from the registry...`);
  // Installed by name and version. `npm install` on its own keeps a locked
  // `file:` tarball that already carries this version, and so does a manifest
  // edited by hand, which is how the app holds a release before it is
  // published.
  const installed = await run('npm', [
    'install', '--save-exact', spec, `--registry=${REGISTRY}`, '--no-audit', '--no-fund',
  ], { cwd: liveDir, inherit: true });
  if (installed.status !== 0) return 1;
  const actual = readPackage(join(liveDir, 'node_modules', pkg.name)).version;
  if (actual !== version) {
    console.error(`npm installed ${pkg.name}@${actual} instead of ${version}.`);
    return 1;
  }
  // The app's contract tests read its lock; it has to hold the published
  // tarball, not the vendored one.
  const lockPath = join(liveDir, 'package-lock.json');
  const entry = existsSync(lockPath)
    ? JSON.parse(readFileSync(lockPath, 'utf8')).packages?.[`node_modules/${pkg.name}`]
    : undefined;
  const tarball = registryTarball(pkg.name, version);
  if (entry?.resolved !== tarball || entry.integrity !== integrity) {
    console.error(`package-lock.json does not lock ${spec} to the published tarball:`);
    console.error(`  resolved   ${entry?.resolved ?? '(no entry)'}   (expected ${tarball})`);
    console.error(`  integrity  ${entry?.integrity ?? '(none)'}   (expected ${integrity})`);
    return 1;
  }
  console.log(`\nInstalled ${pkg.name}@${actual} (${integrity}). Running the app's verification (npm run verify)...`);
  const verified = await run('npm', ['run', 'verify'], { cwd: liveDir, inherit: true });
  if (verified.status !== 0) return 1;

  console.log('');
  console.log(`xmermaid-live now pins ${pkg.name}@${version} from the registry and passes npm run verify.`);
  console.log('Ready to commit, for example:');
  console.log(`  chore: pin ${pkg.name} ${version} from the registry`);
  return 0;
}

async function main() {
  const args = parseArgs(process.argv.slice(2));
  const scriptRepo = resolve(__dirname, '..');
  const repo = resolve(process.env.XMERMAID_RELEASE_DIR ?? scriptRepo);
  const context = {
    repo,
    remote: process.env.XMERMAID_RELEASE_REMOTE ?? 'github',
    workflow: process.env.XMERMAID_RELEASE_WORKFLOW ?? 'publish-npm.yml',
    liveDir: resolve(process.env.XMERMAID_LIVE_DIR ?? join(scriptRepo, '..', 'xmermaid-live')),
  };

  if (args.app) {
    process.exitCode = await pinApp(context);
    return;
  }
  if (args.check) {
    const report = await preflight(context);
    printPreflight(report);
    if (report.checks.every(entry => entry.passed)) printPlan(report);
    else console.error('\nThe release would stop at the checks marked FAIL above.');
    process.exitCode = report.checks.every(entry => entry.passed) ? 0 : 1;
    return;
  }
  process.exitCode = await release(context);
}

if (require.main === module) {
  main().catch((error) => {
    console.error(`[xmermaid release] ${error instanceof Error ? error.message : String(error)}`);
    process.exit(1);
  });
}

module.exports = { REQUIRED_FILES };

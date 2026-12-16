# Production Release Checklist

This checklist is the release-facing contract for xmermaid. It covers the current browser SDK only.

## Scope

- xmermaid provides partial Mermaid support; its README lists which families render and how far.
- The release must not claim full Mermaid compatibility.
- The package must support browser-side SVG rendering for basic flowcharts, publish the `@evangwt/xmermaid/editor` live editor subpath, verify default bundle-relative WASM asset loading in Chrome, and run the live editor browser smoke path through the `@evangwt/xmermaid/editor` subpath with multi-diagram selection, visual rename, preview-only direction control, source direction edit, unsupported visual edit blocking, share hash generation, and SVG export readiness.
- Node/SSR parsing of the root ESM entry and CommonJS `require('@evangwt/xmermaid')` are package compatibility checks, not Node rendering promises.

## Environment

- Install npm dependencies before running release gates.
- Rust, Cargo, `wasm-pack` 0.14.0, and the `wasm32-unknown-unknown` target must be available for the WASM build and workspace tests.
- Chrome or Chromium must be available for packed consumer smoke.
- Set `CHROME_BIN` when CI cannot discover Chrome automatically.

## Required Matrix

`npm run verify:release` runs these required command ids:

| Command id | Command | Owner |
| --- | --- | --- |
| `wasm-js-build` | `npm run build` | toolchain |
| `consumer-pack-install` | `npm run --silent smoke:consumer -- --json` | packaging |
| `docs-support-matrix-sync` | `node scripts/verify-release.cjs --check-docs` | docs |
| `js-unit` | `npm test` | code |
| `ts-typecheck` | `npm run typecheck` | code |
| `rust-workspace` | `cargo test` | code |
| `diff-whitespace` | `git diff --check -- HEAD` | code |

## CI Publishing

- Publish an unpublished package version only. npm does not allow a published version to be replaced.
- Push an annotated `v<package.json version>` tag after the release matrix passes. The `Publish xmermaid to npm` workflow validates the tag/version match, reruns the matrix, and stages the public package for approval.
- npm staging uses the repository's configured npm trusted publisher with GitHub Actions OIDC (`id-token: write`) and emits provenance. It does not require a long-lived npm token in the workflow.
- Staged publishing requires npm CLI 11.15.0 or later. The workflow pins npm 11.17.0; a package maintainer must review and approve the staged package with npm 2FA before the version becomes publicly available.

### One command

`scripts/release.cjs` walks that path, so a release takes one command and one
2FA approval:

- `npm run release:check` is read-only. It verifies the checkout (clean tree,
  `main`, nothing to rebase onto, push access, no `v<version>` tag, the version
  not yet on the registry, `npm audit` at the level the publish workflow
  enforces, a signed-in GitHub CLI), runs the release matrix, packs into a
  temporary directory to check the tarball against the package requirements
  above, and prints the plan.
- `npm run release` repeats the preflight, tags `v<version>`, pushes the tag
  and then `main`, follows the workflow run, and prints the `npm stage approve`
  step. It writes nothing when a check fails, and it never publishes from the
  working machine.
- `npm run release -- --app` waits until the version is public, then pins
  xmermaid-live to it from the registry (its lockfile has to name the
  published tarball) and runs that app's `npm run verify`.

`tests/release.test.ts` runs the script against a local bare repository with
`npm` and `gh` stand-ins.

## Package Requirements

The packed tarball must contain:

- `dist/index.d.ts`
- `dist/support.d.ts`
- `dist/xmermaid.esm.js`
- `dist/xmermaid.cjs`
- `dist/xmermaid_wasm_bg.wasm`
- `README.md`
- `LICENSE`
- `package.json`

The TypeScript declarations must expose:

- `RenderOptions`, `RenderResult`, and `WasmInitOptions`
- `XMermaidDiagnosticCode`, `XMermaidDiagnostic`, and `SourceRange`
- `SecurityLevel`, `SecurityPolicy`, and `DEFAULT_SECURITY_POLICY`
- support matrix APIs including `getSupportMatrix()`, `analyzeSupport()`, and `detectUnsupportedFeatures()`
- the `@evangwt/xmermaid/editor` subpath types including `XMermaidLiveEditor` and `XMermaidLiveEditorOptions`

## Documentation Sync

The docs support matrix sync gate must pass before release. It checks that:

- `package.json.description` says flowchart and partial.
- README says partial Mermaid support.
- README records each supported subset and its limits, including `sequenceDiagram`, `classDiagram`, `stateDiagram`, `erDiagram`, `gantt`, `pie`, and `mindmap`. Existence of a renderer is not a promise that all upstream syntax or layout cases pass.
- README documents diagnostics, quoted/entity-code/FontAwesome label limitations, edges to subgraph ids and hyphenated node ids limitations, and security strict defaults.
- README documents `@evangwt/xmermaid/editor`, packed consumer smoke, Chrome/`CHROME_BIN`, the live editor workflow smoke, live editor direction/safety smoke, `WasmInitOptions.fetch`, first-initialization WASM reuse semantics, and generated SVG sanitization.
- This checklist lists `LICENSE` and the `@evangwt/xmermaid/editor` subpath package contract.
- This checklist includes every default release matrix command id.

## Manual Review

Before publishing:

- Confirm README does not claim full Mermaid compatibility.
- Confirm security policy text says strict is default.
- Confirm `loose` does not imply dangerous URL protocols are allowed.
- Confirm `sanitizeSvg: true` is the default and generated SVG sanitization is not represented as a CSP or sandbox.
- Confirm custom `wasmUrl` / `fetch` guidance says WASM is initialized once and reused after first render.
- Confirm package size and browser render duration from consumer smoke are recorded in the JSON summary, and that the smoke includes ESM import, CommonJS require, `@evangwt/xmermaid/editor` subpath import/require, browser render through default bundle-relative WASM loading, live editor browser import through `@evangwt/xmermaid/editor`, live editor render, and live editor workflow checks including direction controls and unsupported visual edit blocking.
- Confirm no generated `dist/` or `pkg/` artifacts are staged unless the release process explicitly requires them.

## Consumer Pin Flow (xmermaid-live)

Between a renderer change and its npm publish, the live app pins the packed
tarball as `file:vendor/evangwt-xmermaid-X.Y.Z.tgz`. Two traps when re-pinning
a same-named tarball:

- The lockfile's `integrity` hash pins the old bytes. Recompute with
  `openssl dgst -sha512 -binary <tgz> | openssl base64 -A` and update the
  `node_modules/@evangwt/xmermaid` entry, or `npm install` silently serves the
  stale copy.
- The app's `.npmrc` sets `replace-registry-host=always`, which rewrites the
  `file:` resolved path into `file:/registry.npmjs.org/<abs path>` and fails
  with ENOENT. Install with
  `npm_config_replace_registry_host=never npm install`.

## Failure Handling

- `consumer-pack-install` failure belongs to packaging until proven otherwise.
- `docs-support-matrix-sync` failure belongs to docs and release contract drift.
- `wasm-js-build` failure belongs to toolchain.
- `js-unit`, `ts-typecheck`, and `rust-workspace` failures belong to code.
- `diff-whitespace` failure belongs to the current diff.

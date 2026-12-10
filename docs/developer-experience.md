# Developer workflow and integrations

## Ownership

Simoder owns the integrated game runtime. OpenSCP owns mod editing, package
conversion and package inspection. This repository owns the host-only offline
Rust developer CLIs: `simoder-workspace` (pinned workspace verification and
assembly) and `simoder-base-packager` / `simoder-base-reader` (deterministic
`Simoder-Base` USTAR candidates and independent verification). The authoring
compiler and IDE support belong to `Simoder-DevTools-Authoring`, the native MCP
DevTool mod to `Simoder-DevTools-MCP`, SDK declarations to `Simoder-SDK`, and
example mods to `Simoder-Mod-Examples`.

The obsolete developer CLI, standalone inspectors/probes, migration/import
adapters and the earlier CMake composition were retired. No command here builds
or installs `simoder-build.exe`, `sc13-ai-devtools`, a `developer-services`
install component, or `Register-Simoder-MCP.ps1`. No alpha/prototype
backwards-compatibility promise is made; the commitment begins at the real Beta
release.

## Build and verify

```powershell
cargo build --release --workspace
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline
```

The workspace is pinned by `workspace-lock.toml`. `simoder-workspace` verifies
the sibling checkouts against that lock and assembles a reproducible staging
layout:

```powershell
cargo run --release --bin simoder-workspace -- verify --lock workspace-lock.toml --sources ..
cargo run --release --bin simoder-workspace -- assemble --lock workspace-lock.toml --sources .. --output C:\stage\simoder-workspace
```

`simoder-base-packager` emits `base.tar` and `base.provenance.json` from
`Simoder-Base`'s `package-files.json`; `simoder-base-reader` re-verifies the
archive against independently selected native pins:

```powershell
cargo run --release --bin simoder-base-packager -- --source C:\work\Simoder-Base --output C:\stage\base-candidate
cargo run --release --bin simoder-base-reader -- C:\stage\base-candidate\base.tar C:\stage\reader-receipt --source C:\work\Simoder-Base
```

Neither CLI downloads, installs, updates Core selection, grants permissions or
writes into a live game installation. Source membership and notice status come
only from the explicit selector.

## MCP and diagnostics

The optional MCP DevTool mod is built and packaged in `Simoder-DevTools-MCP`.
These CLIs start no MCP server, broker, DevBridge or DevBridge client. Current
MCP tools, session behavior and diagnostic coverage are documented in that
repository; do not infer a replacement capability from the removal of an older
probe.

## Verification boundary

Offline cargo tests cover archive and manifest rules, lock verification and
assembly behavior. They do not prove game-resource selection, installation or
visible simulation effects. Compiler success, SDK declarations and synthetic
protocol tests are not gameplay acceptance. The runtime and its deployment
procedures are maintained in the Simoder repository. Raw experiments and audits
belong in ignored `.analysis/`.

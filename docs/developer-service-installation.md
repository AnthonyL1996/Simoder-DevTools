# Game-owned developer tools

Build the DevTools composition targets: `simoder-build` comes from the explicit
clean pinned `SIMODER_AUTHORING_SOURCE_DIR` checkout, while `sc13-ai-devtools`
comes from the explicit clean pinned `SIMODER_MCP_SOURCE_DIR` checkout. This
repository assembles their outputs; each component owns its own sources.
The Authoring checkout uses the shared `Simoder/crates/simoder-typescript`
crate from a sibling Simoder checkout. Prepare the Rust dependencies for offline
builds, then install DevTools into a fresh staging directory.
Also supply the exact clean `SIMODER_MCP_SOURCE_DIR` pinned by
`cmake/simoder-mcp.lock.cmake`, with its existing .NET dependencies explicitly
restored as described in that repository. The build never restores implicitly.
MCP owns only its service components; this repository retains the mixed manifest,
Authoring capabilities and complete package assembly.
Use `cmake --install <build-directory> --config Release --component developer-services
--prefix <staging-directory>` to stage only the optional service mod.
The developer-service package is `mods/simoder.devtools/`. Copy that complete
directory into the game's `mods/` directory, then enable **Simoder Developer Tools**
in ModLoader. No broker or watcher needs to be started separately.

The runtime owns DevBridge and MCP through the enabled mod's Windows Job Object.
Disabling the mod or ending the game terminates their process tree. The manifest
starts the broker before the MCP game host; the client handles delayed pipe
availability. Services are not automatically restarted after failure.

Run `Register-Simoder-MCP.ps1` from the installed developer mod to configure the
external stdio client. The registered executable and the game-owned MCP host share
the same installed component; `--game-host` selects the owned server mode.
Registration changes client configuration only. It does not enable the mod or
launch an injector.

Installation ownership:

- Simoder: one `d3d9.dll` beside `SimCity.exe`.
- Developer services: optional `mods/simoder.devtools/` directory.
- Authoring compiler/toolchain capabilities: `Tools/` inside the enabled service mod.
- Compiler, editor definitions and optional examples: the separate DevTools installation.

TypeScript script mods compile in Simoder and `simoder-build` without Node.js
or an enabled developer service. The separately maintained Simoder-Base UI
build still uses its existing prepared Node.js adapter.

Native-resource conversion requires a separately declared and
installed resource-converter capability.

After changing a service manifest or executable, disable and re-enable the mod.
If the game is not running, its game-owned services are unavailable.

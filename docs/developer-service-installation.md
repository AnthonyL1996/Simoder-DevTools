# Game-owned developer tools

The game-owned developer service is the optional native MCP DevTool mod built in
`Simoder-DevTools-MCP`: `crates/simoder-mcp` produces `simoder_mcp.dll` and its
manifest declares the `simoder.devtools` package installed under
`mods/simoder.devtools/`. This repository does not build, package or install that
service. It ships `packaging/developer-mod/mod.toml` as a manifest declaration,
but no target in this workspace produces the `simoder_mcp.dll` or the
`Tools/simoder-build.exe` that manifest names.

The earlier CMake composition was retired with that work: there is no `cmake/`
directory, no `SIMODER_AUTHORING_SOURCE_DIR`, `SIMODER_MCP_SOURCE_DIR` or
`SIMODER_BUILD_REA` build switch, no `developer-services` install component and
no `Register-Simoder-MCP.ps1` in this repository.

Installation ownership:

- Simoder: one `d3d9.dll` beside `SimCity.exe`.
- Developer services: optional `mods/simoder.devtools/` directory, installed from
  the MCP repository's release package.
- Authoring compiler and editor definitions: `Simoder-DevTools-Authoring`.

Native trust approval, enabling the mod and registering an MCP client are
runtime or installation actions documented by the MCP repository; this
repository supplies only the offline workspace CLIs described in
[developer workflow and integrations](developer-experience.md).

# Arc 10.9.1 for Windows x64

Arc is a local roadmap editor for indie developers and small teams. Connect Codex or Claude Desktop over read-only MCP to ask what blocks a task and what you can start today. Arc works offline without an AI account.

## What's new since 10.6.2 RC2

- **Project Context** keeps decisions, requirements and constraints in named sections on each map. Agent profiles select sections, stages and tags for a particular role.
- **Focused MCP queries** return summaries, filtered pages and task prerequisites. Clients that retain earlier results can use `if_revision` to avoid receiving unchanged content again.
- **Clearer dependencies** keep tasks blocked when a required source is missing. Dependencies outside a profile remain visible.
- **Updated light and dark themes** give blocked tasks more room for their reasons. Hover for details in dense columns. The overview now shows connected circular nodes.

## Download and install

Choose one asset below. Windows 10 or 11 x64 and OpenGL 3.3 are required. No Rust toolchain or IDE is needed.

- **Arc-Windows-x64-10.9.1.zip** includes the installer, Night Radio demo, guides and source. Extract the ZIP and run the installer.
- **Arc-Setup-10.9.1.exe** installs Arc for the current Windows user.

The automatic GitHub source archives do not include the installer. This prerelease is unsigned.

## Try it in a few minutes

Open the arrow beside **Export**, choose **Import from JSON** and select **Night-Radio.json** from the extracted ZIP. Open **What's next** to see how studio confirmation blocks recording and publication. Open **Context** to inspect the Producer and Sound profiles.

## Update an existing installation

Close Arc and connected MCP clients. Back up the entire **Data** folder next to Arc.exe, including **media**. If maps.json is beside Arc.exe, copy it together with maps.json.bak if present, settings.json and the media folder. Install into the same directory, reopen Arc and verify maps, images and settings. Restart connected clients to refresh their MCP tools.

MCP is optional and read-only. Clients can read every map in the connected file. Profiles filter results and do not enforce permissions.

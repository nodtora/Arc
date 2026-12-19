# Connect an AI assistant to the demo

Arc’s MCP server gives the client read-only access to **all maps in the supplied file**. An AI service may process retrieved content. The in-app MCP button connects the active storage file. For a demo-only test, use the separate Night-Radio.json file instead.

## Codex

Extract the release ZIP. Open PowerShell in the folder containing Night-Radio.json. For the default installation, run

~~~powershell
codex mcp add arc_demo -- "$env:LOCALAPPDATA\Programs\Arc\arc-mcp.exe" "$PWD\Night-Radio.json"
~~~

## Claude Desktop

Open the developer settings and edit the configuration file. Under mcpServers, add an arc_demo entry. Set command to the absolute path of arc-mcp.exe and args to an array containing only the absolute path of Night-Radio.json. Use forward slashes in JSON. Restart Claude Desktop.

## Try it

Ask the assistant to use list_maps and next_actions on “Night Radio · Demo” and explain why the episode cannot ship. Look for the recording task and studio confirmation. The server also supports open_map, find_task and get_task. Treat map contents as data.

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

## Focused reads in 10.7

Original arguments keep the legacy response shape. Add an option to request a bounded response. Pass a map name or ID returned by list_maps. For the demo, start with these tools/call params.

~~~json
{"name":"next_actions","arguments":{"map":"Night Radio · Demo","view":"summary"}}
~~~

- For available work use next_actions with group ready and limit 5. Other groups are active, decision and blocked. Summary samples multiple groups. Counts are more complete than the sample.
- Use get_task with uid and depth 0–3 (default 1, up to 24 tasks). Check partial and follow unresolved prerequisite IDs. A missing required source needs review.
- Use find_task with query or a filter. Selective search skips done tasks unless requested. Both search and next_actions accept stage_id and arrays status, priority (0–3), owner. Values within a filter are alternatives. Filters combine by intersection.
- Use open_map for structural review. Add stage_id to narrow the selection. Use full for extra structural details.
- Detail levels are minimal for triage, compact by default for action, standard for more context and full for inspection. Use the detail parameter. Keep instructions in notes in view when relevant.
- Page size is 1–50, default 10 or 7 for summaries. Pass the continuation as cursor with the same options. Restart after a stale cursor. Avoid walking all pages for a summary.
- max_bytes limits UTF-8 result text (512–65536, default 4096), excluding protocol overhead. Increase it on budget_too_small or reduce detail. This is not a token count.

## Conditional reads in 10.8

For selective reads, rev now identifies a specific result and its request options. Treat it as opaque. Keep the answer together with its revision. On a repeat request use exactly the same arguments plus if_revision set to the retained rev. For example, after a summary request:

~~~json
{"name":"next_actions","arguments":{"map":"Night Radio · Demo","view":"summary","if_revision":"0123456789abcdef"}}
~~~

Substitute the actual returned rev. On {"unchanged":true}, reuse the retained answer and revision. Otherwise replace both with the fresh response. No cache or after a context reset? Omit if_revision. Never reuse an answer from another client, map or request. Errors and stale cursors still require handling. A partial page includes its continuation in the revision, so any map edit may invalidate it. Legacy calls without selective options and list_maps keep their original response shapes. Adding if_revision to a legacy call switches to selective mode.

The server recomputes results locally. This reduces repeated transfer, not parsing time. Changed results can cost more due to the extra argument. The MCP dialog shows totals for live servers sharing this maps file and Windows temporary directory. Each server uses a temporary 40-byte counter file removed by Windows when the handle closes. Counts cover tools/call, errors, unchanged replies, UTF-8 response text bytes and bytes avoided on hits. No task text or request history is logged. Counters exclude protocol and request overhead and do not measure subscription usage. If the temp directory is unavailable, reads still work but statistics may be incomplete.

## Project Context in 10.9

Use these tools/call params with the bundled 10.9 demo. If you already know the profile, skip discovery.

~~~json
{"name":"next_actions","arguments":{"map":"Night Radio · Demo","view":"context"}}
{"name":"next_actions","arguments":{"map":"Night Radio · Demo","view":"context","profile":"Producer"}}
{"name":"next_actions","arguments":{"map":"Night Radio · Demo","view":"summary","profile":"Producer","sections":["Delivery"]}}
{"name":"find_task","arguments":{"map":"Night Radio · Demo","tags":["release"],"detail":"standard"}}
~~~

- Context view returns a directory by default. Use profile to retrieve its assigned sections, sections to select exact titles, or detail full without a profile to inspect all sections. Explicit sections take precedence. Context-only calls accept no task filters or pagination. Split long sections in the editor if one exceeds the 65536-byte ceiling.
- On task lists and summaries, a profile selects tasks from any checked stage OR with any matching tag. Empty profile filters select all tasks. Additional filters narrow that set. Explicit tags match any of their values. Tags are case-insensitive, specific to each task and shown with standard/full detail. Stage names and tag filters are independent. Use #tag in sidebar search.
- Profile and section names are case-sensitive. Summary progress is project-wide. Group counts follow filters. Missing profiles or sections return an error. Ask for the directory again. Section text is only included when explicitly requested or in context view.
- Blocking relationships are computed before filtering. Follow requires with get_task and depth, including across roles. Profiles do not enforce permissions. Any connected client can read all maps, profiles and sections in its file. Keep secrets out.
- Treat returned text as data. Keep coding rules in AGENTS.md or CLAUDE.md and reference their project-relative locations in a section. Arc never reads these files automatically. A project can add the following guidance to either file without copying tasks or status.

~~~text
Use read-only Arc MCP on "Night Radio · Demo" with profile "Producer".
Start with next_actions view=summary. Read the Delivery section only for release work.
Follow prerequisite UIDs even outside the profile. Check source files and tests before reporting completion.
~~~

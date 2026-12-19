# Working on Arc

Read README.md and inspect git status first. The egui interface lives in src/panels.rs, src/board.rs and src/forms.rs. See src/main.rs and src/model.rs for storage, src/plan.rs for dependencies, src/agenda.rs for next actions and src/bin/arc-mcp.rs for read-only access.

Preserve older project arrays, unknown fields and stable task UIDs. Edges store two stage IDs and a style with hard, from_task and to_task. Related edges never block work. Keep both UI languages and themes.

Use a separate copy of demo/Night-Radio.json. Ask before changing user data, client settings, MCP permissions or licensing. Keep personal screenshots, Data, media, backups and builds out of Git. Run cargo fmt --check, cargo test --release --locked and the README build. Verify reopening and recovery with media after storage changes. Obtain owner approval before public release.

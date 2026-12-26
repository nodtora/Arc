<p align="center"><img src="icon.png" width="88" height="88" alt="Arc logo"></p>
<h1 align="center">Arc</h1>
<p align="center"><strong>Arc is a local roadmap editor for indie developers and small teams.</strong></p>
<p align="center">Connect Codex or Claude Desktop through MCP and ask your AI assistant what’s blocking your next build. It can read the tasks, notes and dependencies on your roadmap directly.</p>

<p align="center">
  <img alt="Release candidate 10.9.1" src="https://img.shields.io/badge/RC-10.9.1-3454ff">
  <img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-1674d1">
  <img alt="Rust and egui" src="https://img.shields.io/badge/Rust-egui-c96235">
  <img alt="MCP read only" src="https://img.shields.io/badge/MCP-read--only-198761">
  <img alt="AI clients" src="https://img.shields.io/badge/Codex-Claude%20Desktop-7856ce">
</p>
<p align="center">
  <a href="#quick-start">Quick start</a> · <a href="#ask-your-roadmap">AI integration</a> · <a href="#your-first-map">Your first map</a> · <a href="#backups">Backups</a> · <a href="#build-from-source">Build</a> · <a href="https://github.com/nodtora/Arc/issues">Issues</a>
</p>
<p align="center">
  <a href="https://github.com/nodtora/Arc/releases"><img src="https://img.shields.io/badge/Download%20Arc-3454ff?style=for-the-badge" alt="Download Arc"></a>
  <a href="demo/Night-Radio.json"><img src="https://img.shields.io/badge/Demo%20map-343943?style=for-the-badge" alt="Demo map"></a>
</p>

---

Your writer is finishing the demo script. The artist can start on the environment today, but recording the final scene depends on one line of dialogue. In Arc, connect that line to the recording task. The rest of the script can stay in progress.

**What’s next** shows available work alongside blockers. Select a task to find it on the canvas.

![Night Radio with two tasks ready to start and the recording blocked by studio confirmation](docs/next.png)

## Quick start

1. Open [Releases](https://github.com/nodtora/Arc/releases) and expand **Assets**. Download **Arc-Windows-x64-10.9.1.zip** for the installer and demo, or **Arc-Setup-10.9.1.exe** for the installer alone.
2. Extract the ZIP, run the installer and choose English on first launch. Arc runs on Windows 10 or 11 x64 with OpenGL 3.3. You can use it offline without Rust, an IDE or an AI account.
3. Click the arrow beside **Export**, choose **Import from JSON** and open **Night-Radio.json**.
4. Open **What’s next**. You can check the mic and draw the cover while you wait for the studio. Mark **Record the episode** complete in the demo and watch **Publish the episode** become available.

## Ask your roadmap

> What’s blocking the release? Which tasks can I pick up while I wait?

Click **MCP** and select **Codex** or **Claude Desktop**. Connect your client, restart it if needed, then copy the question into the chat and review it before sending. The assistant can follow dependencies back to the original blocker. In Night Radio, publishing depends on recording, and recording is waiting for studio confirmation.

### Project Context and agent profiles

Open **Context** beside Export. Add named sections for decisions, constraints or links to repository instructions. Under **Agent profiles**, choose stages, tags and the sections each role needs. Save, then open **MCP** and select a profile before copying a question. Use the Night Radio demo’s Producer profile to see how a publishing task depends on a recording outside its scope.

Enter comma-separated tags in the task editor. Search for `#release` in the sidebar to locate matching stages. Existing maps need no migration. Context, tags and profiles travel with the map, including in exports. Review them before sharing.

The MCP server is **read-only**. The client can read **every map in the connected file**, and your AI provider may process the content it retrieves. To try it with just the demo, follow the [isolated MCP setup](docs/MCP.md).

## Your first map

- Click **+** beside **Projects**. Add three stages on the canvas, then give each one a task.
- Choose the arrow tool. Use **Related** for context or **Required** for a prerequisite. Select the prerequisite first, then the task that depends on it.
- Add a note or reference image, set a deadline and record what a blocked task is waiting for. Check for **Saved** before closing.

Arc stores maps locally. To share progress, export a JSON snapshot and have a teammate import it. Each copy evolves independently.

## Backups

Close Arc and copy the entire **Data** folder next to **Arc.exe**. The default location is `%LOCALAPPDATA%\Programs\Arc\Data`. Keep **media** with **maps.json**, **settings.json** and **maps.json.bak** if present.

Older installations may keep maps.json or maps.json.bak directly beside Arc.exe. Arc checks that location first. Back up those files, settings.json and the adjacent media folder separately if both locations exist.

To restore, close Arc, keep the current folder as a fallback and return the backup to its original location. Reopen Arc and check tasks, links and images. The .bak file holds the previous map save. It needs the matching media folder.

## Build from source

On Windows x64, install rustup, MinGW-w64 with gcc and windres on PATH, and NSIS 3 for the installer. Run these commands in PowerShell from the repository root.

~~~powershell
rustup toolchain install stable-x86_64-pc-windows-gnu --component rustfmt
rustup override set stable-x86_64-pc-windows-gnu
cargo fmt --check
cargo test --release --locked
cargo build --release --locked --target x86_64-pc-windows-gnu
makensis /INPUTCHARSET UTF8 installer\Arc.nsi
~~~

Find Arc.exe and arc-mcp.exe in `target\x86_64-pc-windows-gnu\release`. See [third-party notices](ThirdParty.txt).

## Report a bug

[Open an issue](https://github.com/nodtora/Arc/issues) with your Arc and Windows versions, steps to reproduce, expected behavior and actual result. Use the demo map to keep private project details out of screenshots.

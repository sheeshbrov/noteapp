# notes

A small, keyboard-driven, Obsidian-like markdown editor: live preview, `[[links]]`,
graph view, split panes, PDF preview, GitHub auto-sync. Windows app built with Tauri.

## Get the .exe

Every push to `main` builds it on GitHub:

1. Open the **Actions** tab of this repo and click the latest **build windows exe** run.
2. When it finishes (about 10 minutes the first time, faster after), download **notes-windows** at the bottom.
3. Unzip it. You get two files:
   - `notes_0.1.0_x64-setup.exe` installs the app (Start menu entry, uninstaller).
   - `notes.exe` runs as-is, no install.

Windows may say "Windows protected your PC" because the app isn't code-signed:
click **More info → Run anyway**.

To publish a proper download page, push a tag: `git tag v0.1.0 && git push --tags`
and the files are attached to a GitHub release.

## Layout

| path | what |
|---|---|
| `dist/` | the app's pages (generated, committed so the build needs no extra steps) |
| `web/` | the web version it's generated from |
| `vendor/` | libraries bundled so the app works offline |
| `src-tauri/` | native side: files, git, recycle bin, folder picker (`src/lib.rs`) |
| `tools/make_dist.py` | rebuilds `dist/` from `web/`: `python tools/make_dist.py web` |

Fonts: Fantasque Sans Mono (No Loop K), SIL Open Font License — see `web/fonts/OFL.txt`.

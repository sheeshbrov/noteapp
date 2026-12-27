# 笔记 · notes

**A small, fast, keyboard-driven Markdown notes app for Windows and Mac.**
Obsidian-style live preview and `[[links]]`, a Doom Emacs feel, LaTeX maths, graphs you write in plain text, and automatic GitHub sync, all in a ~5 MB app.

![A calculus note with maths, a callout and a graph](docs/editor.png)

<p align="center"><a href="../../releases/latest"><b>⬇ Download the latest version</b></a></p>

---

## Why

Most notes apps are either heavy (Obsidian ≈ 300–400 MB) or plain. 笔记 sits in between. It is a single small app that edits the Markdown files in a folder you choose, stays out of your way, and is driven almost entirely from the keyboard. Your notes stay ordinary `.md` files, so they still open in Obsidian, VS Code or any text editor.

## Features

**Writing**
- Live preview: headings, bold and italics, lists, tables, images, links and HTML render as you type, and turn back into raw Markdown on the line you're editing
- `[[wiki links]]` with backlinks, plus a graph view of how your notes connect
- **LaTeX maths**: `$inline$` and `$$display$$` (KaTeX)
- **Obsidian callouts**: `> [!info]`, `> [!tip]`, `> [!warning]`, `> [!example]` and all the others
- **Graphs written in Markdown**: 2D plots (curves, shaded areas, points) and rotatable 3D surfaces, curves and vectors
- Paste images straight in (they're saved to `attachments/`), view PDFs, embed files with `![[file]]`
- Code files (`.c`, `.py`, `.js`, `.java`, `.rs`, …) open with syntax colours, line numbers and vim-style `~` lines
- Styled blocks: `<div style="font-family: Georgia; font-size: 18px">…</div>` works, filtered so it stays safe
- Export any note to a real PDF with selectable text (uses Microsoft Edge on Windows; on a Mac, Google Chrome or Edge needs to be installed)

**Look**
- 11 themes: light, dark, gruvbox and gruvbox-dark, dracula, doom-dracula, doom-one, doom-one-light, catppuccin mocha and latte, or follow the system
- Doom-style status bar showing the save state, path, position, file type and git status
- Separate **interface**, **note** and **code** fonts, each with its own weight and size: Fantasque Sans Mono, JetBrains Mono, Fira Code, Cascadia Code, IBM Plex Mono, Inter, Source Serif and more
- A different font or text size for a single note (`alt-shift-f`, `alt-f`, `alt-.` and `alt-,`)
- Accent colour, paper grain, line or block or underline caret, and an optional Chinese interface

**Working**
- Split panes, quick switcher, search across all your notes, back and forward history
- Remembers where you were in every note, even after a restart
- Move a note to another folder with fuzzy search (`alt-shift-m`)
- Every shortcut can be changed in settings
- **GitHub sync**: commits and pushes your vault automatically, pulls changes from other devices, and keeps big files out of the repo

<table>
<tr>
<td><img src="docs/plot3d.png" alt="3D plot of a saddle surface"></td>
<td><img src="docs/code.png" alt="A C file in the doom-dracula theme"></td>
</tr>
<tr>
<td><img src="docs/start.png" alt="Start screen"></td>
<td><img src="docs/settings.png" alt="Settings"></td>
</tr>
</table>

## Install

Go to [**Releases**](../../releases/latest) and download the file for your computer.

### Windows

1. Download `notes_x.y.z_x64-setup.exe` and run it.
2. If Windows says *"Windows protected your PC"*, click **More info → Run anyway**. The app isn't code-signed, which is normal for small open projects.

Prefer no installer? Download `notes.exe` instead and run it directly. Works on Windows 10 and 11.

### Mac

1. Download `notes_x.y.z_universal.dmg`, open it, and drag **notes** into **Applications**. One download works on both Apple Silicon (M1–M4) and Intel Macs.
2. The first time you open it, macOS says it *"can't be opened because it is from an unidentified developer"*, because the app isn't signed with a paid Apple developer account. **Right-click** (or control-click) the app in Applications, choose **Open**, then **Open** again. After that it opens normally.
   - On newer macOS versions, if there is no Open button: go to **System Settings → Privacy & Security**, scroll down, and click **Open Anyway** next to notes.

Works on macOS 10.15 (Catalina) and newer.

### Then

Open the app, press **alt-o** and choose your notes folder. You can use an existing Obsidian vault.

> On a Mac, the shortcuts use the **Option** key wherever this page says **alt**, and **Control** where it says **ctrl**.

## Writing graphs

**2D:**

````markdown
```plot
title: area under sin x
y = sin(x)
y = cos x
area: sin(x), 0..pi   # area = 2
points: (pi/2, 1) max
x: -pi..2pi
```
````

**3D** (drag to rotate, scroll to zoom):

````markdown
```plot3d
z = x^2 - y^2
curve: (cos t, sin t, t/4), 0..4pi
vector: (1, 1, 2) v
x: -2..2
y: -2..2
```
````

**Supported:**
- functions: `sin cos tan sec csc cot`, their inverses, `sinh cosh tanh sqrt cbrt abs ln log exp floor ceil`
- constants: `pi` and `e`
- you can write `2x`, `3sin x` and `x^2` naturally

## Keyboard shortcuts

| | |
|---|---|
| `ctrl-p` | find a note |
| `ctrl-k` | search everything |
| `alt-x` | all commands |
| `alt-n` | new note |
| `ctrl-e` | reading / editing |
| `alt-m` | source mode with line numbers |
| `ctrl-g` | graph |
| `alt-\` / `alt--` | split right / below |
| `alt-[` / `alt-]` | back / forward |
| `alt-shift-m` | move note to a folder |
| `alt-f` · `alt-.` · `alt-,` | text size for this note |
| `alt-shift-f` | font for this note |
| `ctrl-shift-e` | export to PDF |
| `ctrl-b` | toggle sidebar |
| `ctrl-,` | settings |
| `alt-o` / `alt-shift-o` | open a folder / reopen the last one |

You can rebind all of these in **settings → keys**.

## Sync your vault with GitHub

1. Install Git and sign in to GitHub once, for example with the [GitHub CLI](https://cli.github.com/) (`gh auth login`).
   - **Windows:** install [Git](https://git-scm.com/).
   - **Mac:** run `xcode-select --install` in Terminal, or `brew install git gh` if you use Homebrew.
2. Open your notes folder in the app, press **alt-x** and run **git: set up GitHub sync**.

The app creates a private repo for your notes (or connects to one you give it), then saves, commits and pushes in the background and pulls changes from your other devices. Files over 10 MB are left out automatically. If you use a proxy, set it with **git: set proxy**.

## Build it yourself

The Windows and Mac builds run on GitHub Actions. Every push to `main` produces both, which you can download from the run's **Artifacts** (`notes-windows`, `notes-macos`). Pushing a tag such as `v0.2.0` also publishes them as a release.

| path | what's in it |
|---|---|
| `web/` | the app itself (HTML, CSS, JS, the CodeMirror editor bundle, fonts) |
| `dist/` | the app prepared for the desktop build: run `python tools/make_dist.py web` |
| `vendor/` | libraries bundled so the app works offline (marked, KaTeX, d3, DOMPurify, highlight.js, pdf.js) |
| `src-tauri/` | the native side in Rust (Tauri 2): files, git, recycle bin, folder picker |
| `.github/workflows/build.yml` | the Windows and Mac builds |

To build locally you need [Rust](https://rustup.rs/) and the [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your system. Then:

```sh
python tools/make_dist.py web
cd src-tauri && cargo tauri build
```

## Credits

Built with [Tauri](https://tauri.app/), [CodeMirror 6](https://codemirror.net/), [KaTeX](https://katex.org/), [marked](https://marked.js.org/), [d3](https://d3js.org/), [DOMPurify](https://github.com/cure53/DOMPurify), [highlight.js](https://highlightjs.org/) and [pdf.js](https://mozilla.github.io/pdf.js/).
Default font: [Fantasque Sans Mono](https://github.com/belluzj/fantasque-sans) (SIL Open Font License, see `web/fonts/OFL.txt`). Theme colours follow gruvbox, Dracula, Doom Emacs and Catppuccin.

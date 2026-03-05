# Markdown Editor

A minimal native Markdown editor built with Rust and egui.

## Features

- Open `.md` / `.txt` files via native file dialog
- Edit with a monospace text editor
- Save and Save As
- Unsaved changes indicator (● in title bar)
- Word and character count in status bar

## Building

```bash
cargo build --release
```

Then run:

```bash
./target/release/markdown_editor
```

## Keyboard Shortcuts

| Shortcut     | Action    |
|--------------|-----------|
| Ctrl+O       | Open file |
| Ctrl+S       | Save      |
| Ctrl+Shift+S | Save As   |

## Dependencies

- [`eframe`](https://github.com/emilk/egui) — window + UI framework
- [`rfd`](https://github.com/PolyMeilex/rfd) — native file dialogs

## What's Next

Natural next additions in order of complexity:

- [x] Split pane with live Markdown preview (`pulldown-cmark`)
- [x] File tree sidebar (vault/folder mode)
- [ ] `[[Wikilink]]` support and backlinks panel
- [ ] Fuzzy file search (`nucleo`)
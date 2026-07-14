# lumen

*A beautiful native Markdown editor.*

`lumen` is a desktop GUI editor built with [egui](https://crates.io/crates/eframe).
A resizable split shows your Markdown source on the left and a typeset,
syntax-highlighted preview on the right. Four themes, system fonts, file
dialogs, and a clean menu bar.

## Features

- Resizable source ⟷ preview split (drag the divider)
- Rendered Markdown: headings, **bold**/*italic*/~~strike~~, `code`,
  syntax-highlighted code blocks, tables, lists, blockquotes, task lists
- Four themes: Dark, Midnight, Light, Paper
- Font zoom (`⌘+`/`⌘-`), zen read mode (`⌘E` toggle editor, `⌘P` toggle preview)
- Open / Save / Save-As dialogs ([rfd](https://crates.io/crates/rfd))
- Live word/character/line count and cursor position

## Install

```bash
cargo install --path .
```

## Usage

```bash
lumen notes.md                # open a file
lumen                         # blank document
```

| Shortcut | Action |
|---|---|
| `⌘S` save · `⌘⇧S` save-as · `⌘O` open |
| `⌘+` / `⌘-` | zoom text |
| `⌘E` / `⌘P` | toggle editor (zen read) / preview |

## Status

Native window, ~5.6 MB binary. Robust on large documents and edge-case inputs.

License: MIT.

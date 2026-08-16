# MyOutliner

**MyOutliner** is a fast, keyboard-first, distraction-free desktop outliner application written in Rust. Powered by [`egui`](https://github.com/emilk/egui) / [`eframe`](https://docs.rs/eframe/latest/eframe/) and backed by an embedded **SQLite** database with full-text search (**FTS5**), it provides an intuitive workflow for hierarchical note-taking, task tracking, and document planning.

---

## Key Features

- ⚡ **Fast & Keyboard-First**: Seamlessly structure thoughts, tasks, and notes without taking your hands off the keyboard.
- 🌳 **Hierarchical Outlining**: Unlimited nesting depth with smooth indent/outdent, splitting, merging, and node reordering.
- 🔍 **Zoom & Focus**: Zoom into any sub-tree to focus on individual topics, complete with breadcrumb navigation.
- 🖱️ **Drag-and-Drop**: Reorder bullets using mouse drag with visual drop indicators and floating preview.
- 📝 **Attached Notes**: Add rich notes to any outline bullet with `Shift+Enter`.
- ✅ **Task Completion**: Check off items (`✓`) with visual strike-through and greyed styling.
- 💾 **Auto-Saving SQLite Backend**: Saves changes automatically to local `outline.db` backed by FTS5 full-text indexing.
- 📤 **Multi-Format Export**: Export outlines to **Org Mode** (`.org`), **Markdown** (`.md`), **OPML** (`.opml`), and **JSON** (`.json`).

---

## Keyboard Shortcuts & Controls

### Outline Navigation & Editing

| Action | Shortcut / Gesture |
| :--- | :--- |
| **New Item / Split Line** | `Enter` |
| **Indent (Nest)** | `Tab` |
| **Outdent (Un-nest)** | `Shift + Tab` |
| **Merge with Previous Item** | `Backspace` *(when cursor is at position 0)* |
| **Move Focus Up / Down** | `Up` / `Down` Arrow keys |
| **Reorder Item Up / Down** | `Alt + Up` / `Down` (or `Ctrl + Up` / `Down`) |
| **Toggle Task Completion** | `Ctrl + Enter` (or Right-click on bullet) |
| **Add / Edit Note** | `Shift + Enter` |
| **Exit Note back to Title** | `Shift + Enter` or `Escape` |
| **Zoom In to Item** | `Ctrl + ]` (or Ctrl-click bullet) |
| **Zoom Out** | `Ctrl + [` |

### Mouse & UI Controls

- **Bullet Click**: Toggle expand/collapse child items (`▼` / `▶`).
- **Bullet Drag**: Click and drag bullet (`•`, `▼`, `✓`) to reorder items.
- **Bullet Right-Click**: Toggle completion status.
- **Canvas Right-Click**: Open outline context menu:
  - **Zoom Location**: Navigate back up breadcrumbs when zoomed into sub-trees.
  - **Export...**: Export outline to `.org`, `.md`, `.opml`, or `.json`.
  - **Clear**: Reset outline to a single root node named after the current directory.

---

## Export Formats

MyOutliner supports exporting the current view or zoomed sub-tree into multiple standard formats:

1. **Org Mode (`.org`)**: Formats headings with hierarchical stars (`* Heading`, `** Subheading`) and `DONE` task keywords.
2. **Markdown (`.md`)**: Indented bullet lists using `- Task` and `- [x] Completed task` syntax.
3. **OPML XML (`.opml`)**: Standard outline format compatible with Workflowy, OmniOutliner, and mind mapping software.
4. **JSON (`.json`)**: Raw structured JSON containing UUIDs, parent-child relationships, notes, and timestamps.

---

## Building and Running

### Prerequisites

Ensure you have the Rust toolchain installed (`cargo` and `rustc`).

### Commands

A `Makefile` is provided for convenience:

```bash
# Build standard release binary
make release

# Build Windows release binary (.exe) via MinGW cross-compilation
make win

# Run application locally
make run

# Run unit and integration tests
make test

# Install binary to ~/.local/bin/myoutliner
make install
```

To specify a custom installation target directory:

```bash
make install PREFIX=/usr/local/bin
```

---

## Architecture Overview

- `src/main.rs`: Entry point initializing `eframe` window and application settings.
- `src/model.rs`: Tree data model (`OutlinerTree`) built on [`indextree`](https://crates.io/crates/indextree) arena allocation.
- `src/controller.rs`: Tree manipulation methods (indent, outdent, split, merge, move, zoom).
- `src/gui/app.rs`: Main `eframe::App` event loop, theme styling, status bar, and context menu handlers.
- `src/gui/tree_view.rs`: Recursive `egui` rendering engine for bullet trees, note fields, drag-and-drop preview, and input handling.
- `src/db.rs`: SQLite persistence layer using `rusqlite` with FTS5 search indexing.
- `src/export.rs`: Converters for Markdown, Org Mode, OPML, and JSON formats.

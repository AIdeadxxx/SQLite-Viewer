# SQLite Viewer

[🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [← Home](README.md)

A Windows desktop app for browsing SQLite databases. The interface is built with Rust and egui, and databases are opened strictly in read-only mode.

## Features

- Open `.db`, `.sqlite`, and `.sqlite3` files from the file dialog or by drag and drop.
- Browse tables and views, see table row counts, and search object names.
- View data in pages of 1,000 rows with horizontal and vertical scrolling.
- Sort the loaded page by clicking a column heading.
- Search rows on the current page.
- Click a cell to inspect its full text value and copy it.
- Export the current filtered page to CSV.
- Inspect columns, data types, primary keys, `NOT NULL` constraints, indexes, and foreign keys.
- Custom window title bar and controls, plus a dark theme with violet gradients.

Sorting and row search apply to the current page. BLOB values are shown as `<BLOB N bytes>`.

## Build

Install stable Rust and Cargo, then run:

```powershell
cargo build --release
```

The executable is created at `target\release\sqlite-viewer.exe`.

## Built with

- Rust
- eframe / egui and egui_extras
- rusqlite with bundled SQLite
- rfd for the native file picker

The app makes no network requests and does not modify the opened database.


# SQLite Viewer

[🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [← Home](README.md)

A Windows desktop app for browsing SQLite databases. The interface is built with Rust and egui. Databases are opened in read-only mode, and the app does not run data-modifying commands.

## Quick start

1. Launch `sqlite-viewer.exe`.
2. Click **Open File** or drag a SQLite file into the window. The file picker also lets you choose files with other extensions.
3. Select a table in the left panel.
4. Switch between the **Data** and **Structure** tabs.

Files with `.db`, `.sqlite`, and `.sqlite3` extensions are supported. Choose **All files** to try another extension.

## Using the app

### Table list

The left panel lists tables and views. Tables show their total row count. Use the search box to filter the list by name, then select an object to open it.

### Data

- The app loads up to 1,000 rows per page. Use **Back** and **Next** to move between pages; the entire database is not loaded into memory.
- Drag column-header borders to resize columns. Use horizontal and vertical scrolling for wide tables.
- Click a column heading to sort the current page. Click it again to reverse the order.
- The search box above the table filters rows on the current page only.
- Click a cell to inspect its full text value, even when it does not fit in the column. Copy the value from the detail window.
- `NULL` is shown distinctly; BLOB values appear as `<BLOB N bytes>`.
- **Export CSV** saves the current page with the active filter applied.

Search and sorting apply only to the loaded page, not the entire table. This avoids loading all database rows into memory.

### Structure

The **Structure** tab shows each column's name and type, primary key (`PK`) and `NOT NULL` markers, indexes, and foreign keys.

### Window controls

The app has a custom title bar. Its right-side buttons minimize, maximize, and close the window. Drag the title bar to move the window; double-click it to toggle maximized state.

## Displayed values

Tables named `sqlite_%` are hidden. Views appear alongside tables, but their row counts are not calculated. Integers, real numbers, and text appear as values; `NULL` is gray, and BLOB values are represented by their size. Decoding BLOB contents is not currently supported.

## Technical overview

### Database access and safety

SQLite is opened with the `SQLITE_OPEN_READ_ONLY` flag. The app does not edit or delete data in the opened database and makes no network requests.

Database objects are listed from `sqlite_master`. Table schema details are loaded with `PRAGMA table_info`, `PRAGMA index_list`, and `PRAGMA foreign_key_list`. Table and index names are escaped when SQL statements are built.

### Performance

Database reads run on a background thread so queries do not block window rendering. A page fetches 1,000 rows plus one extra row to determine whether another page exists. The app does not load the entire database into memory.

Row filtering and sorting currently run in memory on the loaded page only. CSV export also covers that page and respects the active filter.

### Project layout

| Path | Purpose |
| --- | --- |
| `src/main.rs` | Window setup and eframe startup |
| `src/app.rs` | App state, background responses, and UI |
| `src/db.rs` | Read-only connection, queries, pagination, and schema |
| `src/theme.rs` | Colors and interface styling |
| `assets/demo.gif` | Animated demo |

### Technology stack

- **Stable Rust** and Cargo — language and build tool.
- **eframe / egui** — native window and UI components.
- **egui_extras** — data table with resizable columns.
- **rusqlite** with the `bundled` feature — SQLite access with SQLite included in the build.
- **rfd** — native file picker.
- **anyhow** — contextual error handling.

## Build from source

Install stable Rust and Cargo, then run this from the project directory:

```powershell
cargo build --release
```

The executable is created at `target\release\sqlite-viewer.exe`. You can also build and run it with `cargo run --release`.

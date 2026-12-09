use anyhow::{Context, Result};
use rusqlite::{Connection, OpenFlags, types::ValueRef};
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    thread,
};

#[derive(Clone, Debug)]
pub struct DbObject {
    pub name: String,
    pub kind: String,
    pub count: Option<i64>,
}
#[derive(Clone, Debug)]
pub struct Column {
    pub name: String,
    pub data_type: String,
    pub not_null: bool,
    pub pk: i64,
}
#[derive(Clone, Debug)]
pub struct Index {
    pub name: String,
    pub unique: bool,
    pub columns: String,
}
#[derive(Clone, Debug)]
pub struct ForeignKey {
    pub table: String,
    pub from: String,
    pub to: String,
}
#[derive(Clone, Debug)]
pub struct Structure {
    pub columns: Vec<Column>,
    pub indexes: Vec<Index>,
    pub foreign_keys: Vec<ForeignKey>,
}
#[derive(Clone, Debug)]
pub enum Cell {
    Null,
    Text(String),
    Blob(usize),
}
#[derive(Clone, Debug)]
pub struct Page {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Cell>>,
    pub has_more: bool,
    pub elapsed_ms: u128,
}

pub enum Request {
    Open(PathBuf),
    Fetch(String, i64),
    Structure(String),
}
pub enum Response {
    Opened(PathBuf, Vec<DbObject>),
    Page(Page),
    Structure(Structure),
    Error(String),
}

pub fn spawn_worker() -> (Sender<Request>, Receiver<Response>) {
    let (tx, rx) = mpsc::channel::<Request>();
    let (out, responses) = mpsc::channel::<Response>();
    thread::spawn(move || {
        let mut conn: Option<Connection> = None;
        while let Ok(req) = rx.recv() {
            let result: Result<Response> = (|| match req {
                Request::Open(path) => {
                    let db =
                        Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY)
                            .context("Не удалось открыть базу данных в режиме только для чтения")?;
                    let mut stmt = db.prepare("SELECT type, name FROM sqlite_master WHERE type IN ('table','view') AND name NOT LIKE 'sqlite_%' ORDER BY type, name")?;
                    let mut items: Vec<DbObject> = stmt
                        .query_map([], |r| {
                            Ok(DbObject {
                                kind: r.get(0)?,
                                name: r.get(1)?,
                                count: None,
                            })
                        })?
                        .collect::<rusqlite::Result<_>>()?;
                    for item in &mut items {
                        if item.kind == "table" {
                            let q = format!("SELECT COUNT(*) FROM {}", quote(&item.name));
                            item.count = Some(db.query_row(&q, [], |r| r.get(0))?);
                        }
                    }
                    drop(stmt);
                    conn = Some(db);
                    Ok(Response::Opened(path, items))
                }
                Request::Fetch(table, offset) => {
                    let db = conn.as_ref().context("База данных не открыта")?;
                    let start = std::time::Instant::now();
                    let sql = format!("SELECT * FROM {} LIMIT 1001 OFFSET ?1", quote(&table));
                    let mut stmt = db.prepare(&sql)?;
                    let names = stmt.column_names().map(str::to_owned).collect::<Vec<_>>();
                    let mut rows = stmt.query([offset])?;
                    let mut data = Vec::new();
                    while let Some(row) = rows.next()? {
                        let mut cells = Vec::new();
                        for i in 0..names.len() {
                            cells.push(match row.get_ref(i)? {
                                ValueRef::Null => Cell::Null,
                                ValueRef::Integer(v) => Cell::Text(v.to_string()),
                                ValueRef::Real(v) => Cell::Text(v.to_string()),
                                ValueRef::Text(v) => {
                                    Cell::Text(String::from_utf8_lossy(v).into_owned())
                                }
                                ValueRef::Blob(v) => Cell::Blob(v.len()),
                            });
                        }
                        data.push(cells);
                    }
                    let has_more = data.len() > 1000;
                    data.truncate(1000);
                    Ok(Response::Page(Page {
                        columns: names,
                        rows: data,
                        has_more,
                        elapsed_ms: start.elapsed().as_millis(),
                    }))
                }
                Request::Structure(table) => {
                    let db = conn.as_ref().context("База данных не открыта")?;
                    let mut stmt = db.prepare(&format!("PRAGMA table_info({})", quote(&table)))?;
                    let columns = stmt
                        .query_map([], |r| {
                            Ok(Column {
                                name: r.get(1)?,
                                data_type: r.get(2)?,
                                not_null: r.get::<_, i64>(3)? != 0,
                                pk: r.get(5)?,
                            })
                        })?
                        .collect::<rusqlite::Result<Vec<_>>>()?;
                    let mut stmt = db.prepare(&format!("PRAGMA index_list({})", quote(&table)))?;
                    let raw = stmt
                        .query_map([], |r| {
                            Ok((r.get::<_, String>(1)?, r.get::<_, i64>(2)? != 0))
                        })?
                        .collect::<rusqlite::Result<Vec<_>>>()?;
                    let mut indexes = Vec::new();
                    for (name, unique) in raw {
                        let mut s = db.prepare(&format!("PRAGMA index_info({})", quote(&name)))?;
                        let cols = s
                            .query_map([], |r| r.get::<_, Option<String>>(2))?
                            .collect::<rusqlite::Result<Vec<_>>>()?
                            .into_iter()
                            .flatten()
                            .collect::<Vec<_>>()
                            .join(", ");
                        indexes.push(Index {
                            name,
                            unique,
                            columns: cols,
                        });
                    }
                    let mut stmt =
                        db.prepare(&format!("PRAGMA foreign_key_list({})", quote(&table)))?;
                    let foreign_keys = stmt
                        .query_map([], |r| {
                            Ok(ForeignKey {
                                table: r.get(2)?,
                                from: r.get(3)?,
                                to: r.get(4)?,
                            })
                        })?
                        .collect::<rusqlite::Result<Vec<_>>>()?;
                    Ok(Response::Structure(Structure {
                        columns,
                        indexes,
                        foreign_keys,
                    }))
                }
            })();
            match result {
                Ok(value) => {
                    let _ = out.send(value);
                }
                Err(e) => {
                    let _ = out.send(Response::Error(format!("{e:#}")));
                }
            }
        }
    });
    (tx, responses)
}
pub fn quote(identifier: &str) -> String {
    format!("\"{}\"", identifier.replace('"', "\"\""))
}

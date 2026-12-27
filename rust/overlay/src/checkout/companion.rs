// Copyright 2026 NotoriousPyro
//
// Use of this source code is governed by an MIT-style
// license that can be found in the LICENSE file or at
// https://opensource.org/licenses/MIT.

//! What a clone knows of a baseline besides its graph: the parsed files, which of them had
//! errors, and the links by file. Another clone needs them to show an edit without parsing
//! the whole project. The file is a cache of parsed files with two more tables.
use super::*;

const TABLES: [&str; 4] = ["extracts", "briefs", "degraded", "unfit"];
/// SQLite takes values up to 1 GB.
const PART: usize = 256 << 20;

fn create(db: &Connection) -> Result<()> {
    db.execute_batch(TABLES_OF_FILES).map_err(storage)
}

/// Write them for a baseline to a new file. What the cache lacks is left out.
pub fn write(root: &Path, git: &GitIdentity, pin: &Pin, to: &Path) -> Result<()> {
    drop(cache_db(root, git)?);
    fs::File::create_new(to).map_err(storage)?;
    let db = Connection::open(to).map_err(storage)?;
    db.execute_batch("PRAGMA journal_mode=OFF; PRAGMA synchronous=OFF")
        .map_err(storage)?;
    create(&db)?;
    let from = root.join(extracts(git, 3));
    db.execute(
        "ATTACH ? AS own",
        [from.to_str().ok_or(Error::Unsupported)?],
    )
    .map_err(storage)?;
    db.execute_batch(
        "BEGIN; CREATE TEMP TABLE wanted(k TEXT PRIMARY KEY) WITHOUT ROWID;
         CREATE TABLE links(at INTEGER PRIMARY KEY, data BLOB NOT NULL)",
    )
    .map_err(storage)?;
    {
        let mut add = db
            .prepare("INSERT OR IGNORE INTO wanted VALUES(?)")
            .map_err(storage)?;
        for (path, digest) in &pin.files {
            add.execute([extract_key(&pin.key.extraction, path, digest)])
                .map_err(storage)?;
        }
    }
    for table in TABLES {
        db.execute_batch(&format!(
            "INSERT INTO main.{table} SELECT * FROM own.{table} WHERE k IN (SELECT k FROM wanted)"
        ))
        .map_err(storage)?;
    }
    for part in links::of(pin).unwrap_or_default().chunks(PART) {
        db.execute("INSERT INTO links(data) VALUES(?)", [part])
            .map_err(storage)?;
    }
    db.execute_batch("COMMIT; DETACH own").map_err(storage)?;
    db.close().map_err(|(_, e)| storage(e))
}

/// Take over a file from `write` for the same baseline of this clone.
pub(super) fn take(root: &Path, git: &GitIdentity, pin: &Pin, file: &Path) -> Result<()> {
    let db = Connection::open(file).map_err(storage)?;
    let links = db
        .prepare("SELECT data FROM links ORDER BY at")
        .and_then(|mut stmt| {
            stmt.query_map([], |r| r.get::<_, Vec<u8>>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()
        })
        .map_err(storage)?
        .concat();
    db.execute_batch("DROP TABLE links").map_err(storage)?;
    db.close().map_err(|(_, e)| storage(e))?;
    if let Some(path) = links::beside(pin) {
        let own = (&pin.key, &pin.files);
        links::save(&path, own, &pin.files, &|_, _| None, &links);
    }
    // A clone without parsed files takes the file itself. The link fails if there are some.
    let own = root.join(extracts(git, 3));
    let mut log = own.clone().into_os_string();
    log.push("-wal");
    if !Path::new(&log).exists() && fs::hard_link(file, &own).is_ok() {
        return Ok(());
    }
    let db = cache_db(root, git)?;
    db.execute(
        "ATTACH ? AS new",
        [file.to_str().ok_or(Error::Unsupported)?],
    )
    .map_err(storage)?;
    db.execute_batch("BEGIN IMMEDIATE").map_err(storage)?;
    for table in TABLES {
        db.execute_batch(&format!(
            "INSERT OR IGNORE INTO main.{table} SELECT * FROM new.{table}"
        ))
        .map_err(storage)?;
    }
    db.execute_batch("COMMIT; DETACH new").map_err(storage)
}

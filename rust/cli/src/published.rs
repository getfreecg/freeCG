// Copyright 2026 NotoriousPyro
//
// Use of this source code is governed by an MIT-style
// license that can be found in the LICENSE file or at
// https://opensource.org/licenses/MIT.

//! A repository of a team server for an agent that has no clone of it.
use crate::cache;
use crate::dashboard::team::{self, Remote};
use crate::supply::Team;
use freecg_contracts::RECOVERY_SCOPE;
use freecg_overlay::{catalog::Catalog, checkout::Snapshot};
use freecg_sync::{client, hash};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    process,
    sync::{atomic::AtomicBool, Mutex, PoisonError},
    time::{Duration, Instant},
};

/// How long an answer may be behind a new publication.
const FRESH: Duration = Duration::from_secs(60);
/// Files whose text is kept.
const TEXTS: usize = 2_000;
/// Files to try before this token counts as one that may not read source.
const TRIES: usize = 5;
/// What stands for one file that the server does not give.
const MISSING: &str = "(the team server does not have the text of this file, or it is too large)\n";

pub struct Published {
    remote: Remote,
    /// Whether this token gets source at all.
    readable: bool,
    checked: Instant,
    /// The server does not answer. This is what was kept from it.
    away: bool,
    texts: Mutex<HashMap<String, String>>,
    /// Why the last source that was missing did not come.
    trouble: Mutex<Option<String>>,
}

fn generation(team: &Team) -> Result<u64, String> {
    let name = &team.repository;
    let all = team::list(&team.server)?;
    let found = all.iter().find(|p| p.name == *name);
    found.map(|p| p.generation).ok_or_else(|| {
        format!("the team server has no repository `{name}`, or this token may not read it")
    })
}

/// How the files of this repository begin in the cache.
fn prefix(team: &Team) -> String {
    let of = format!("{} {}", team.server.address(), team.repository);
    format!("whole-{}-", &hash(of.as_bytes())[..16])
}

/// The last index that came from there.
fn kept(cache: &Path, team: &Team) -> Option<Catalog> {
    let root = cache::child(cache, team::CACHE, true).ok()?;
    let own = prefix(team);
    let mut found: Vec<(_, PathBuf, String)> = (fs::read_dir(&root).ok()?.flatten())
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let rest = name.strip_prefix(&own)?.strip_suffix(".sqlite")?;
            let commit = rest.split_once('-')?.0.to_owned();
            Some((
                entry.metadata().ok()?.modified().ok()?,
                entry.path(),
                commit,
            ))
        })
        .collect();
    found.sort();
    let never = AtomicBool::new(false);
    found.iter().rev().find_map(|(_, file, commit)| {
        let snapshot = Snapshot::delivered(file, commit).ok()?;
        Catalog::new(snapshot, &root, &never).ok()
    })
}

/// The index as the server has it, with the words of all files. It is kept for later.
fn whole(cache: &Path, team: &Team) -> Result<Catalog, String> {
    let root = cache::child(cache, team::CACHE, true)?;
    let never = AtomicBool::new(false);
    // No commit has an empty name, so this is the visible one.
    let of = client::offer(&team.server, &team.repository, "").map_err(|e| e.to_string())?;
    if of.scope != RECOVERY_SCOPE {
        return Err("it has indexes of another version of freeCG".into());
    }
    if !of.commit.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("invalid reply".into());
    }
    let own = prefix(team);
    let file = root.join(format!(
        "{own}{}-{}.sqlite",
        of.commit,
        &hash(of.sha256.as_bytes())[..16]
    ));
    let open = || {
        let snapshot = Snapshot::delivered(&file, &of.commit)?;
        Catalog::new(snapshot, &root, &never)
    };
    if file.is_file() {
        if let Ok(catalog) = open() {
            return Ok(catalog);
        }
        let _ = fs::remove_file(&file);
    }
    let part = root.join(format!("{own}{}.part", process::id()));
    let _ = fs::remove_file(&part);
    let wanted = (&*of.commit, false);
    let got = client::download(&team.server, &team.repository, wanted, &part, &never);
    let moved = got
        .map_err(|e| e.to_string())
        .and_then(|_| fs::rename(&part, &file).map_err(|e| e.to_string()));
    if let Err(why) = moved {
        let _ = fs::remove_file(&part);
        return Err(why);
    }
    // Older ones. One that another process reads stays on Windows, and is read on elsewhere.
    for entry in fs::read_dir(&root).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with(&own) && name.ends_with(".sqlite") && entry.path() != file {
            let _ = fs::remove_file(entry.path());
        }
    }
    open().map_err(|e| format!("{e:?}"))
}

impl Published {
    pub fn open(cache: &Path, team: &Team) -> Result<(Self, Catalog), String> {
        let generation = match generation(team) {
            Ok(generation) => generation,
            // A server that answers and refuses is no reason to use the kept one.
            Err(why) if team.server.answers() => return Err(why),
            Err(why) => {
                let catalog = kept(cache, team).ok_or(why)?;
                let remote = Remote {
                    server: team.server.clone(),
                    name: team.repository.clone(),
                    generation: 0,
                };
                return Ok((Self::new(remote, false, true), catalog));
            }
        };
        let (remote, catalog) = match whole(cache, team) {
            Ok(catalog) => {
                let remote = Remote {
                    server: team.server.clone(),
                    name: team.repository.clone(),
                    generation,
                };
                (remote, catalog)
            }
            // Another version, another store or no right to it. Questions in plain words
            // find less in this one.
            Err(_) => {
                let found = team::Team::open(cache, &team.server, &team.repository, generation)?;
                (found.remote, found.catalog)
            }
        };
        let files = catalog.snapshot().files.iter().take(TRIES);
        let readable = files
            .into_iter()
            .any(|(path, expected)| remote.source(path, expected).is_ok());
        Ok((Self::new(remote, readable, false), catalog))
    }

    fn new(remote: Remote, readable: bool, away: bool) -> Self {
        Self {
            remote,
            readable,
            checked: Instant::now(),
            away,
            texts: Mutex::default(),
            trouble: Mutex::default(),
        }
    }

    /// Whether the server has a newer generation. One that does not answer has none.
    pub fn outdated(&mut self, team: &Team) -> bool {
        if self.checked.elapsed() < FRESH {
            return false;
        }
        self.checked = Instant::now();
        let now = generation(team);
        self.away = now.is_err() && !team.server.answers();
        now.is_ok_and(|now| now != self.remote.generation)
    }

    pub fn source(&self, path: &str, expected: &str) -> Option<String> {
        let mut texts = self.texts.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(text) = texts.get(path) {
            return Some(text.clone());
        }
        match self.remote.source(path, expected) {
            Ok(text) => {
                if texts.len() >= TEXTS {
                    texts.clear();
                }
                texts.insert(path.into(), text.clone());
                Some(text)
            }
            Err(why) => {
                let mut trouble = self.trouble.lock().unwrap_or_else(PoisonError::into_inner);
                *trouble = Some(format!("{path}: {why}"));
                self.readable.then(|| MISSING.into())
            }
        }
    }

    /// What to say if an answer needs source that did not come.
    pub fn trouble(&self) -> String {
        let trouble = self.trouble.lock().unwrap_or_else(PoisonError::into_inner);
        if self.away {
            return format!(
                "the team server does not answer, and the source of `{}` is only there. \
                 freecg_search, freecg_callers, freecg_callees, freecg_impact and \
                 freecg_files work without.",
                self.remote.name
            );
        }
        format!(
            "the team server gave no source of `{}` ({}). This token may not read it, or the \
             server does not keep it. freecg_search, freecg_callers, freecg_callees, \
             freecg_impact and freecg_files work without.",
            self.remote.name,
            trouble.as_deref().unwrap_or("unknown reason")
        )
    }

    pub fn title(&self) -> String {
        let Remote {
            name, generation, ..
        } = &self.remote;
        if self.away {
            return format!(
                "`{name}`, as it was when the team server last answered. It does not answer now"
            );
        }
        format!("`{name}`, generation {generation} on the team server")
    }

    /// An answer in words that fit a repository which is not on this machine.
    pub fn say(&self, text: &str) -> String {
        let text = text
            .replacen(
                "from your working tree, uncommitted edits included",
                "from the published version",
                1,
            )
            .replacen("tests and uncommitted edits included", "tests included", 1);
        format!(
            "Published version of {}. Its files are not on this machine: get more of them from \
             freeCG, not with Read or grep.\n\n{text}",
            self.title()
        )
    }
}

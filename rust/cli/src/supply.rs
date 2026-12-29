// Copyright 2026 NotoriousPyro
//
// Use of this source code is governed by an MIT-style
// license that can be found in the LICENSE file or at
// https://opensource.org/licenses/MIT.

//! Finished indexes from a team server, so that a new machine need not make its own.
//! The checkout and its edits are never sent, only the name of the repository and a commit.
use freecg_contracts::RECOVERY_SCOPE;
use freecg_overlay::checkout::Supply;
use freecg_sync::client::{self, Server};
use std::{
    path::Path,
    sync::{atomic::AtomicBool, Mutex, PoisonError},
};

pub struct Team {
    pub server: Server,
    pub repository: String,
    said: Mutex<Option<String>>,
}

impl Team {
    pub fn new(server: Server, repository: String) -> Self {
        Self {
            server,
            repository,
            said: Mutex::default(),
        }
    }

    /// What came of it, if the server was asked since the last call.
    pub fn said(&self) -> Option<String> {
        let mut said = self.said.lock().unwrap_or_else(PoisonError::into_inner);
        said.take()
    }
}

impl Supply for Team {
    fn offer(&self, commit: &str) -> Result<String, String> {
        let found =
            client::offer(&self.server, &self.repository, commit).map_err(|e| e.to_string())?;
        if found.scope != RECOVERY_SCOPE {
            return Err("it has indexes of another version of freeCG".into());
        }
        Ok(found.commit)
    }

    fn fetch(&self, commit: &str, to: &Path, cancel: &AtomicBool) -> Result<String, String> {
        client::download(&self.server, &self.repository, (commit, false), to, cancel)
            .map(|of| of.sha256)
            .map_err(|e| e.to_string())
    }

    fn parsed(&self, commit: &str, to: &Path, cancel: &AtomicBool) -> Result<(), String> {
        client::download(&self.server, &self.repository, (commit, true), to, cancel)
            .map(drop)
            .map_err(|e| e.to_string())
    }

    fn tell(&self, result: Result<&str, &str>) {
        let text = match result {
            Ok(commit) => format!("the index of commit {commit} came from there"),
            Err(why) => format!("not used, so this index was made here: {why}"),
        };
        *self.said.lock().unwrap_or_else(PoisonError::into_inner) = Some(text);
    }
}

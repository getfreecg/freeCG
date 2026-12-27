// Copyright 2026 NotoriousPyro
//
// Use of this source code is governed by an MIT-style
// license that can be found in the LICENSE file or at
// https://opensource.org/licenses/MIT.

//! A commit as a difference to the baseline of another one. A baseline is a whole
//! database, so a commit or a branch switch writes a new one only if none is near.
use super::{bootstrap, companion, *};

/// The largest difference is one part in `SHARE` of the files, or `FEW` files. In
/// TypeORM a jump over 3% of the files writes half as much as a new baseline, and in
/// freeCG one over half of the files writes as much. Every query also has to leave
/// out the replaced symbols: with a sixth of the files it took 4.3 ms, not 2.6 ms.
const SHARE: usize = 20;
const FEW: usize = 20;

pub(super) fn near(distance: usize, files: usize) -> bool {
    distance <= (files / SHARE).max(FEW)
}

/// A pinned baseline with the content of the commit that was asked for.
struct Found {
    pin: Pin,
    head: Inventory,
    /// Committed files that the baseline does not have.
    blobs: BTreeMap<String, Vec<u8>>,
    parsed: usize,
    /// What a scan of the checkout has read, for this `head`.
    seen: inventory::Seen,
}

/// The identity of a baseline of this commit with what the compiler wrote, and the
/// committed files if they had to be read for that.
fn with_build(
    root: &Path,
    git: &GitIdentity,
    source: decode::Source<'_>,
    cancel: &AtomicBool,
) -> Result<(GitIdentity, Option<Tree>)> {
    let mut git = git.clone();
    let Some(builds) = source.2 else {
        return Ok((git, None));
    };
    let mut tree = None;
    if !builds.expected() && !builds.jars.expected() {
        // Only a new baseline is worth a look for packages below the root.
        if cache::has(root, &git)? {
            return Ok((git, None));
        }
        let read = Tree::read(&git, source.1, cancel)?;
        builds.jars.update(read.paths(), read.build_files())?;
        if !builds.below(read.packages()) && builds.jars.key()?.is_empty() {
            return Ok((git, Some(read)));
        }
        tree = Some(read);
    }
    let tree = match tree {
        Some(tree) => tree,
        None => Tree::read(&git, source.1, cancel)?,
    };
    builds.update(tree.paths(), tree.packages(), true)?;
    builds.jars.update(tree.paths(), tree.build_files())?;
    git.key.build = builds.key(tree.paths())?;
    let jars = builds.jars.key()?;
    if !jars.is_empty() {
        git.key.build = hash(json!([git.key.build, jars]).to_string());
    }
    Ok((git, Some(tree)))
}

/// Files of the same content in two trees for which a baseline has other compiler output.
fn unlike(
    root: &Path,
    other: &GitIdentity,
    (tree, known): (&Tree, &Tree),
    builds: Option<&Builds>,
) -> Result<usize> {
    let Some(files) = cache::stated(root, other)? else {
        return Ok(tree.len());
    };
    let differs = |path: &&str| {
        let its = files.get(*path).and_then(|d| d.split_once(['+', '~']));
        let own = builds.and_then(|builds| builds.hash_of(path));
        tree.agrees(known, path) && its.map(|its| its.1) != own.as_deref()
    };
    Ok(tree.paths().filter(differs).count())
}

/// Somewhere to get a finished baseline from, such as a team server.
pub trait Supply {
    /// The commit of the best baseline it has for a checkout of this commit.
    fn offer(&self, commit: &str) -> std::result::Result<String, String>;
    /// Write the one of this commit to a new file. Returns its digest.
    fn fetch(
        &self,
        commit: &str,
        to: &Path,
        cancel: &AtomicBool,
    ) -> std::result::Result<String, String>;
    /// The same for the parsed files of this commit, from `companion`.
    fn parsed(
        &self,
        commit: &str,
        to: &Path,
        cancel: &AtomicBool,
    ) -> std::result::Result<(), String>;
    /// The commit that was taken over, or why there is none.
    fn tell(&self, result: std::result::Result<&str, &str>);
}

/// Take over a baseline that would serve this checkout.
fn receive(
    root: &Path,
    git: &GitIdentity,
    backup: &Path,
    (extractor, project, builds): decode::Source<'_>,
    cancel: &AtomicBool,
    supply: &dyn Supply,
) -> std::result::Result<String, String> {
    if builds.is_some_and(Builds::expected) {
        return Err("this checkout has output of the Lean compiler, which the server lacks".into());
    }
    let commit = supply.offer(&git.head)?;
    let lacks = |_| format!("its commit {commit} is not in this clone");
    let mut other = git.at(&commit).map_err(lacks)?;
    other.key.build = String::new();
    let theirs = Project::committed(&other).map_err(lacks)?;
    if freecg_worktrees::extraction_key(&super::config(extractor, &theirs)) != git.key.extraction {
        return Err("the settings of this checkout are not those of the server".into());
    }
    let fail = |e| format!("{e:?}");
    let known = Tree::read(&other, project, cancel).map_err(lacks)?;
    let tree = Tree::read(git, project, cancel).map_err(fail)?;
    let distance = tree.distance(&known);
    if !near(distance, tree.len()) {
        return Err(format!(
            "its commit {commit} is too far from this one, {distance} files differ"
        ));
    }
    let file = backup.with_extension("fetched");
    let taken = supply.fetch(&commit, &file, cancel).and_then(|digest| {
        let files = bootstrap::delivered(&file, &commit).map_err(fail)?;
        if !files.keys().map(String::as_str).eq(known.paths()) {
            return Err("its files are not those of the commit".into());
        }
        cache::adopt(root, &other, &files, &file, &digest).map_err(fail)
    });
    let _ = fs::remove_file(&file);
    let pin = taken?;
    // Without them the first edit parses all files, which is slow but right.
    if supply.parsed(&commit, &file, cancel).is_ok() {
        let _ = companion::take(root, &other, &pin, &file);
    }
    let _ = fs::remove_file(&file);
    Ok(commit)
}

/// The nearest baseline of another commit that can serve this one.
fn nearest(
    root: &Path,
    git: &GitIdentity,
    own: Option<Tree>,
    cancel: &AtomicBool,
    source: decode::Source<'_>,
) -> Result<Option<Found>> {
    let candidates = cache::candidates(root, git)?;
    if candidates.is_empty() {
        return Ok(None);
    }
    let tree = match own {
        Some(tree) => tree,
        None => Tree::read(git, source.1, cancel)?,
    };
    let mut ranked = Vec::new();
    for other in candidates {
        // Git can have dropped the commit of an old baseline.
        let Ok(known) = Tree::read(&other, source.1, cancel) else {
            check(cancel)?;
            continue;
        };
        let mut distance = tree.distance(&known);
        if near(distance, tree.len()) && other.key.build != git.key.build {
            distance += unlike(root, &other, (&tree, &known), source.2)?;
        }
        if near(distance, tree.len()) {
            ranked.push((distance, other, known));
        }
    }
    ranked.sort_by(|a, b| (a.0, &a.1.head).cmp(&(b.0, &b.1.head)));
    for (distance, other, known) in ranked {
        // Another process can have removed it. A damaged one is no reason to fail.
        let Ok(Some(pin)) = cache::pin(root, &other) else {
            continue;
        };
        let mut blobs = BTreeMap::new();
        let head = tree.inventory(git, (&known, &pin.files), cancel, |path, bytes| {
            blobs.insert(path.to_owned(), bytes.to_vec());
            Ok(())
        })?;
        log::note("a near index serves", &[("changed", distance as u64)]);
        return Ok(Some(Found {
            pin,
            head,
            blobs,
            parsed: 0,
            seen: inventory::Seen::default(),
        }));
    }
    Ok(None)
}

/// The baseline of this commit, else the nearest one, else a new one.
fn find(
    root: &Path,
    git: &GitIdentity,
    backup: &Path,
    config: &Value,
    cancel: &AtomicBool,
    source: decode::Source<'_>,
    supply: Option<&dyn Supply>,
) -> Result<Found> {
    if config.get("scip_v1").is_some() || !config_matches(config, source.0) {
        return Err(Error::WrongView);
    }
    let whole = |(pin, parsed): (Pin, usize)| Found {
        head: plain(&pin.files),
        pin,
        blobs: BTreeMap::new(),
        parsed,
        seen: inventory::Seen::default(),
    };
    let (git, own) = with_build(root, git, source, cancel)?;
    let git = &git;
    // Two processes must not fetch the same one.
    let mut turn = None;
    if let Some(pin) = cache::pin(root, git)? {
        log::note("the index of this commit serves", &[]);
        return Ok(whole((pin, 0)));
    }
    if let Some(found) = nearest(root, git, own, cancel, source)? {
        return Ok(found);
    }
    if let Some(supply) = supply {
        turn = Some(cache::turn(root, git, cancel)?);
        if let Some(pin) = cache::pin(root, git)? {
            return Ok(whole((pin, 0)));
        }
        phase("fetch");
        let received = receive(root, git, backup, source, cancel, supply);
        check(cancel)?;
        supply.tell(match &received {
            Ok(commit) => Ok(commit),
            Err(reason) => Err(reason),
        });
        if received.is_ok() {
            log::note("fetched an index from the team server", &[]);
            if let Some(pin) = cache::pin(root, git)? {
                return Ok(whole((pin, 0)));
            }
            if let Some(found) = nearest(root, git, None, cancel, source)? {
                return Ok(found);
            }
        }
    }
    log::note("a new index is needed", &[]);
    // Another process may be at it. Its result is quicker to wait for, and two
    // builds of a large project may not fit into memory.
    let _turn = match turn {
        Some(turn) => turn,
        None => cache::turn(root, git, cancel)?,
    };
    std::thread::scope(|scope| {
        let (send, written) = std::sync::mpsc::sync_channel(1);
        // The files on disk are read while the index is written, which uses few threads.
        // The first view then reads only those that changed since.
        let scan = scope.spawn(move || {
            let mut seen = inventory::Seen::default();
            if let Ok(head) = written.recv() {
                // The view scans again and tells of a failure.
                let _ = inventory::scan_against(git, source.1, &head, &mut seen, cancel);
            }
            seen
        });
        let writing = |files: &Inventory| {
            // Views of a commit have no files on disk.
            if source.2.is_some() {
                let _ = send.send(plain(files));
            }
        };
        let built = bootstrap::build(
            root,
            git,
            backup,
            config,
            cancel,
            source,
            None,
            &writing,
            cache::adopt,
        );
        drop(send);
        let seen = scan.join().map_err(|_| Error::Corrupt)?;
        built.map(|built| Found {
            seen,
            ..whole(built)
        })
    })
}

/// Parsed files of an older version that nobody wrote for so long are removed.
const UNUSED: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// Remove unused baselines of the clone with everything that belongs to them.
fn tidy(root: &Path, git: &GitIdentity) -> Result<()> {
    for (fingerprint, sha256) in cache::prune(root, git)? {
        let view = View {
            repository: format!("{fingerprint}:{sha256}"),
            generation: 1,
        };
        let _ = fs::remove_file(root.join(format!("csr-{}.bin", hash(key(&view)))));
    }
    // Older versions kept their parsed files here, which can be many gigabytes. One that
    // is still in use beside this one writes to its own.
    for version in [1, 2] {
        let old = root.join(extracts(git, version));
        let written = fs::metadata(&old).and_then(|meta| meta.modified());
        let age = written.ok().and_then(|at| at.elapsed().ok());
        if age.is_none_or(|age| age < UNUSED) {
            continue;
        }
        for suffix in ["", "-wal", "-shm"] {
            let mut name = old.clone().into_os_string();
            name.push(suffix);
            let _ = fs::remove_file(name);
        }
    }
    for entry in fs::read_dir(root).map_err(storage)?.flatten() {
        let name = entry.file_name();
        let Some(rest) = name.to_str().and_then(|n| n.strip_prefix("commit-")) else {
            continue;
        };
        let owner = rest.split('-').next().unwrap_or_default();
        if !root.join(format!("freecg-v1-{owner}")).exists() {
            let _ = fs::remove_file(entry.path());
        }
    }
    Ok(())
}

impl Checkout {
    /// Open a checkout at its current HEAD. Returns the number of files parsed for
    /// a new baseline. `backup` is an unused private path on the volume of the cache.
    pub fn attach(
        root: &Path,
        checkout: &Path,
        backup: &Path,
        config: &Value,
        cancel: &AtomicBool,
        extractor: Extractor,
        project: Project,
    ) -> Result<(Self, usize)> {
        let all = (root, checkout, backup);
        Self::attach_from(all, config, cancel, extractor, project, None)
    }

    /// As `attach`, but ask for a finished baseline before making one.
    pub fn attach_from(
        (root, checkout, backup): (&Path, &Path, &Path),
        config: &Value,
        cancel: &AtomicBool,
        extractor: Extractor,
        project: Project,
        supply: Option<&dyn Supply>,
    ) -> Result<(Self, usize)> {
        let git = discover(checkout, config)?;
        let builds = Builds::of(root, &git)?;
        let source = (&extractor, &project, Some(&builds));
        let found = find(root, &git, backup, config, cancel, source, supply)?;
        bootstrap::unmoved(checkout, config, &git)?;
        // Without a note another worktree could remove this baseline once it is closed,
        // which only costs a new one. A full disk must not prevent answers.
        if cache::record(root, &git, &found.pin.key).is_ok() {
            let _ = tidy(root, &git);
            builds.jars.tidy();
        }
        let mut own = Self::over(root, git, found.pin, found.head, config)?;
        let mut seen = found.seen;
        if KEPT && seen.is_empty() {
            seen = inventory::Seen::load(&own.seen_file(), &own.head);
        }
        own.seen = Mutex::new(seen);
        own.builds = Some(builds);
        Ok((own.with_project(extractor, project)?, found.parsed))
    }

    /// Go on after HEAD moved, with the baseline that is already open. Returns
    /// false if this needs `attach`.
    pub fn follow(&mut self, cancel: &AtomicBool) -> Result<bool> {
        // The scan that asks for this can have seen a large build.
        if self.builds.as_ref().is_some_and(Builds::moved) {
            return Ok(false);
        }
        let Some(pin) = self.pin.as_ref().filter(|_| self.blobs.is_none()) else {
            return Ok(false);
        };
        let now = discover(&self.git.checkout_root, &self.config)?;
        if now.status == Status::Ambiguous
            || now.key.clone != self.git.key.clone
            || now.key.extraction != self.git.key.extraction
            || now.admin_dir != self.git.admin_dir
            || now.checkout_root != self.git.checkout_root
        {
            return Ok(false);
        }
        let Ok(known) = now
            .at(&pin.key.commit)
            .and_then(|base| Tree::read(&base, &self.project, cancel))
        else {
            check(cancel)?;
            return Ok(false);
        };
        let tree = Tree::read(&now, &self.project, cancel)?;
        let distance = tree.distance(&known);
        if !near(distance, tree.len()) {
            log::note(
                "the commit is far from this index",
                &[("files", tree.len() as u64), ("changed", distance as u64)],
            );
            return Ok(false);
        }
        let head = tree.inventory(&now, (&known, &pin.files), cancel, |_, _| Ok(()))?;
        let seen = self.seen.get_mut().map_err(storage)?;
        seen.rebase(&self.head, &head);
        self.head = head;
        self.git = now;
        Ok(true)
    }
}

/// The view of one commit without any checkout's edits. `git` comes from
/// [`GitIdentity::at`]. The baseline is shared with the checkouts of the clone.
pub fn committed(
    root: &Path,
    git: &GitIdentity,
    backup: &Path,
    config: &Value,
    cancel: &AtomicBool,
    extractor: Extractor,
    project: Project,
) -> Result<Snapshot> {
    if git.key.extraction != freecg_worktrees::extraction_key(config) {
        return Err(Error::WrongView);
    }
    // Without compiler output, so that a commit has the same graph everywhere.
    let source = (&extractor, &project, None);
    let mut found = find(root, git, backup, config, cancel, source, None)?;
    if git.partial() {
        // Nothing on the disk makes up for a file that was not downloaded.
        let tree = Tree::read(git, &project, cancel)?;
        if tree.absent() > 0 {
            return Err(Error::Storage(format!(
                "this partial clone lacks {} files of the commit, fetch them first",
                tree.absent()
            )));
        }
        // A checkout can have made the baseline before they were there.
        let blobs = &mut found.blobs;
        found.head = tree.inventory(git, (&tree, &found.head), cancel, |path, bytes| {
            blobs.insert(path.to_owned(), bytes.to_vec());
            Ok(())
        })?;
    }
    let private = format!(
        "commit-{}-{}.sqlite",
        found.pin.key.fingerprint(),
        git.key.fingerprint()
    );
    let mut own = Checkout::over(root, git.clone(), found.pin, found.head, config)?;
    own.private = root.join(private);
    own.blobs = Some(found.blobs);
    let own = own.with_project(extractor, project)?;
    let mut snapshot = own.sync(cancel)?;
    snapshot.parsed += found.parsed;
    snapshot.reused &= found.parsed == 0;
    snapshot._pin = own.pin;
    Ok(snapshot)
}

#![forbid(unsafe_code)]
mod files;
use files::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs::{self, File, Metadata},
    io,
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

const LOG: &str = ".sweep-manifest.json";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    version: u8,
    by_date: bool,
    moves: Vec<Entry>,
}

// Derive every destination from a single validated filename. Never trust
// arbitrary paths or directory names from a manifest.
#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Entry {
    name: String,
    suffix: u32,
    bytes: u64,
    modified_ns: i128,
}
impl Entry {
    fn directory(&self, root: &Path, dated: bool, create: bool) -> io::Result<PathBuf> {
        let cat =
            category(&self.name).ok_or_else(|| io::Error::other("invalid manifest filename"))?;
        let mut dir = root.join(cat);
        check_dir(&dir, create)?;
        if dated {
            dir.push(month(self.modified_ns)?);
            check_dir(&dir, create)?;
        }
        Ok(dir)
    }
    fn matches(&self, m: &Metadata) -> io::Result<bool> {
        Ok(m.is_file()
            && !hidden_or_link(m)
            && m.len() == self.bytes
            && timestamp(m.modified()?) == self.modified_ns)
    }
}

struct Action {
    entry: Entry,
    from: PathBuf,
    to: PathBuf,
}

fn available(
    dir: &Path,
    name: &str,
    reserved: &mut HashSet<PathBuf>,
) -> io::Result<(PathBuf, u32)> {
    for n in 0..=u32::MAX {
        let path = dir.join(numbered(name, n));
        if metadata(&path)?.is_none() && reserved.insert(path.clone()) {
            return Ok((path, n));
        }
    }
    Err(io::Error::other("no available filename"))
}

fn organize(root: &Path, dated: bool) -> io::Result<Vec<Action>> {
    // Explorer may launch sweep.exe from the folder being organized.
    let executable = std::env::current_exe()?.canonicalize()?;
    let mut entries = fs::read_dir(root)?.collect::<io::Result<Vec<_>>>()?;
    entries.sort_by_key(|item| item.file_name());
    let mut actions = Vec::new();
    let mut reserved = HashSet::new();
    for item in entries {
        let Ok(name) = item.file_name().into_string() else {
            eprintln!("Skipping non-Unicode name {:?}", item.file_name());
            continue;
        };
        if category(&name).is_none() {
            continue;
        }
        let m = item.metadata()?;
        if !m.is_file() || hidden_or_link(&m) {
            continue;
        }
        if item.file_name() == executable.file_name().unwrap_or_default()
            && item.path().canonicalize()? == executable
        {
            continue;
        }
        let mut entry = Entry {
            name,
            suffix: 0,
            bytes: m.len(),
            modified_ns: timestamp(m.modified()?),
        };
        let dir = entry.directory(root, dated, false)?;
        let (to, suffix) = available(&dir, &entry.name, &mut reserved)?;
        entry.suffix = suffix;
        actions.push(Action {
            entry,
            from: item.path(),
            to,
        });
    }
    Ok(actions)
}

fn restore(root: &Path, log: Manifest) -> io::Result<Vec<Action>> {
    let mut actions = Vec::new();
    let mut reserved = HashSet::new();
    for entry in log.moves {
        let dir = entry.directory(root, log.by_date, false)?;
        let from = dir.join(numbered(&entry.name, entry.suffix));
        if metadata(&from)?.is_none() {
            // A write-ahead entry may not have moved yet, or was restored.
            if let Some(m) = metadata(&root.join(&entry.name))?
                && entry.matches(&m)?
            {
                continue;
            }
            return Err(io::Error::other(format!("missing source {from:?}")));
        }
        let (to, _) = available(root, &entry.name, &mut reserved)?;
        actions.push(Action { entry, from, to });
    }
    Ok(actions)
}

fn verify(action: &Action) -> io::Result<()> {
    let m = fs::symlink_metadata(&action.from)?;
    if !action.entry.matches(&m)? {
        return Err(io::Error::other(format!(
            "source changed: {:?}",
            action.from
        )));
    }
    Ok(())
}

fn read_log(path: &Path) -> io::Result<Option<Manifest>> {
    let Some(m) = metadata(path)? else {
        return Ok(None);
    };
    if !m.is_file() || hidden_or_link(&m) {
        return Err(io::Error::other("unsafe manifest"));
    }
    let log: Manifest = serde_json::from_reader(File::open(path)?)?;
    if log.version != 1 {
        return Err(io::Error::other("unsupported manifest version"));
    }
    Ok(Some(log))
}

fn save(root: &Path, log: &Manifest) -> io::Result<()> {
    let mut tmp = NamedTempFile::new_in(root)?;
    serde_json::to_writer_pretty(&mut tmp, log)?;
    tmp.as_file().sync_all()?;
    tmp.persist(root.join(LOG))?;
    Ok(())
}

struct Lock(PathBuf);
impl Drop for Lock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn acquire_lock(root: &Path) -> io::Result<Lock> {
    let path = root.join(".sweep.lock");
    File::create_new(&path)
        .map_err(|e| io::Error::new(e.kind(), format!("cannot create {path:?}: {e}")))?;
    Ok(Lock(path))
}

fn display(actions: &[Action]) -> io::Result<()> {
    for action in actions {
        verify(action)?;
        println!("{:?} -> {:?}", action.from, action.to);
    }
    Ok(())
}

/// Only apply the exact moves shown before confirmation, even if new files arrive.
pub fn preview_sort(
    root: &Path,
    dated: bool,
    confirm: impl FnOnce() -> io::Result<bool>,
) -> io::Result<()> {
    let actions = organize(root, dated)?;
    display(&actions)?;
    println!("Preview: {} file(s) to move.", actions.len());
    if actions.is_empty() || !confirm()? {
        println!("No files moved.");
        return Ok(());
    }
    let _lock = acquire_lock(root)?;
    for action in &actions {
        action.entry.directory(root, dated, false)?;
        verify(action)?;
        if metadata(&action.to)?.is_some() {
            return Err(io::Error::other(
                "Destination changed. Please preview again.",
            ));
        }
    }
    apply(root, dated, false, &actions)
}

/// Preview or apply one top-level sweep or undo. Preview performs no writes.
pub fn run(root: &Path, by_date: bool, undo: bool, execute: bool) -> io::Result<()> {
    let _lock = execute.then(|| acquire_lock(root)).transpose()?;
    let path = root.join(LOG);
    let mut dated = by_date;
    let actions = if undo {
        let log = read_log(&path)?.ok_or_else(|| io::Error::other("no sweep manifest found"))?;
        dated = log.by_date;
        restore(root, log)?
    } else {
        organize(root, dated)?
    };
    display(&actions)?;
    if !execute {
        println!(
            "Preview: {} move(s). Use --execute to apply.",
            actions.len()
        );
        return Ok(());
    }
    apply(root, dated, undo, &actions)
}

fn apply(root: &Path, dated: bool, undo: bool, actions: &[Action]) -> io::Result<()> {
    let path = root.join(LOG);
    if !undo && !actions.is_empty() {
        // Refuse to replace an unrelated or malformed file at the log path.
        read_log(&path)?;
        for action in actions {
            action.entry.directory(root, dated, true)?;
        }
        save(
            root,
            &Manifest {
                version: 1,
                by_date: dated,
                moves: actions.iter().map(|a| a.entry.clone()).collect(),
            },
        )?;
    }
    for action in actions {
        action.entry.directory(root, dated, false)?;
        verify(action)?;
        // Unlike rename, link creation atomically fails if the target exists.
        fs::hard_link(&action.from, &action.to).map_err(|e| {
            io::Error::new(
                e.kind(),
                format!("cannot link {:?} to {:?}: {e}", action.from, action.to),
            )
        })?;
        fs::remove_file(&action.from).map_err(|e| {
            io::Error::new(
                e.kind(),
                format!("both names remain, cannot unlink {:?}: {e}", action.from),
            )
        })?;
    }
    if undo {
        fs::remove_file(path)?;
    }
    println!("Moved {} file(s).", actions.len());
    Ok(())
}

#[cfg(test)]
mod tests;

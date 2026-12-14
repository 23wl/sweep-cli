use super::{Plan, Rules};
use std::{
    collections::HashMap,
    fs::OpenOptions,
    io,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

struct Seen {
    stamp: (u64, i128),
    since: Option<Instant>,
}
pub struct Watch {
    root: PathBuf,
    files: HashMap<String, Seen>,
}

fn idle(path: &Path) -> bool {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(0);
    }
    options.open(path).is_ok_and(|file| file.try_lock().is_ok())
}
impl Watch {
    pub fn start(plan: &Plan) -> Self {
        let files = plan
            .actions
            .iter()
            .map(|a| {
                (
                    a.entry.name.clone(),
                    Seen {
                        stamp: (a.entry.bytes, a.entry.modified_ns),
                        since: None,
                    },
                )
            })
            .collect();
        Self {
            root: plan.root.clone(),
            files,
        }
    }
    pub fn poll(&mut self, dated: bool, rules: &Rules, now: Instant) -> io::Result<usize> {
        let mut plan = Plan::scan(&self.root, dated, rules)?;
        let mut next = HashMap::new();
        plan.actions.retain(|a| {
            let stamp = (a.entry.bytes, a.entry.modified_ns);
            let mut seen = self.files.remove(&a.entry.name).unwrap_or(Seen {
                stamp,
                since: Some(now),
            });
            if seen.stamp != stamp {
                seen = Seen {
                    stamp,
                    since: Some(now),
                };
            }
            if let Some(start) = seen.since {
                if !idle(&a.from) {
                    seen.since = Some(now);
                } else if now.duration_since(start) >= Duration::from_secs(2) {
                    return true;
                }
            }
            next.insert(a.entry.name.clone(), seen);
            false
        });
        self.files = next;
        plan.execute()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ignores_baseline_and_waits_for_quiet_files() -> io::Result<()> {
        let d = tempfile::tempdir()?;
        let root = d.path();
        let rules = Rules::default();
        std::fs::write(root.join("old.jpg"), "old")?;
        let mut watch = Watch::start(&Plan::scan(root, false, &rules)?);
        let file = root.join("new.jpg");
        std::fs::write(&file, "x")?;
        let now = Instant::now();
        let mut tick = |s| watch.poll(false, &rules, now + Duration::from_secs(s));
        assert_eq!(tick(0)?, 0);
        std::fs::write(&file, "changed")?;
        assert_eq!(tick(2)?, 0);
        let lock = std::fs::File::open(&file)?;
        lock.lock()?;
        assert_eq!(tick(4)?, 0);
        drop(lock);
        assert_eq!(tick(5)?, 0);
        assert_eq!(tick(6)?, 1);
        assert!(root.join("old.jpg").exists());
        assert!(root.join("Images/new.jpg").exists());
        Ok(())
    }
}

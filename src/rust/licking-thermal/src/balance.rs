use crate::recovery::{Entry, Kind, Op, Store};
use crate::util::*;
use std::fs;
use std::io::Write;

#[derive(Debug, PartialEq, Eq)]
pub enum Apply {
    Applied,
    Skipped,
    Failed,
}
impl From<bool> for Apply {
    fn from(ok: bool) -> Self {
        if ok {
            Self::Applied
        } else {
            Self::Failed
        }
    }
}
trait Nodes {
    fn matches(&self, e: &Entry) -> bool;
    fn mode(&self, path: &str) -> Option<u32>;
    fn read(&self, path: &str) -> String;
    fn chmod(&mut self, e: &Entry, mode: u32) -> bool;
    fn write(&mut self, e: &Entry, value: &str) -> Option<bool>;
}
#[cfg(test)]
fn begin(
    store: &Store,
    pending: &mut Vec<Entry>,
    entries: Vec<Entry>,
    apply: impl FnMut(&Entry) -> bool,
) -> bool {
    run_batch(store, Kind::Profile, pending, entries, apply, |_| false)
}
pub fn run_batch<A: Into<Apply>>(
    store: &Store,
    kind: Kind,
    pending: &mut Vec<Entry>,
    entries: Vec<Entry>,
    mut apply: impl FnMut(&Entry) -> A,
    mut undo: impl FnMut(&Entry) -> bool,
) -> bool {
    if !pending.is_empty() || entries.is_empty() {
        return false;
    }
    let Ok(mut journal) = store.batch(kind, &entries) else {
        return false;
    };
    let mut skipped_group = None;
    for entry in entries {
        if skipped_group.as_ref() == Some(&entry.path) {
            if journal.write_all(b"s").is_err() {
                return false;
            }
            continue;
        }
        if (entry.op == Op::Service && crate::universal::service_state(&entry.path) != "running")
            || (entry.op == Op::Charge
                && (!System.matches(&entry) || read_trim(&entry.path) != entry.value))
        {
            if journal.write_all(b"s").is_err() {
                return false;
            }
            continue;
        }
        if journal.write_all(b"+").is_err() {
            return false;
        }
        let result = apply(&entry).into();
        if result == Apply::Skipped || (result == Apply::Failed && undo(&entry)) {
            if journal.write_all(b"-").is_err() {
                if result != Apply::Skipped {
                    pending.push(entry);
                } else if store.save(kind, pending).is_err() {
                    warn_once(&entry.path, "could not cancel skipped journal entry");
                }
                return false;
            }
            if entry.op == Op::Command {
                while let Some(last) = pending.last().filter(|e| e.path == entry.path) {
                    if !undo(last) || journal.write_all(b"-").is_err() {
                        return false;
                    }
                    pending.pop();
                }
                skipped_group = Some(entry.path.clone());
            }
            warn_once(
                &entry.path,
                if result == Apply::Skipped {
                    "target changed before write; skipped"
                } else {
                    "write failed, original state restored"
                },
            );
            continue;
        }
        pending.push(entry);
        if result != Apply::Applied {
            return false;
        }
    }
    !pending.is_empty()
}
struct System;
impl System {
    fn verified(&self, e: &Entry, write: bool) -> Option<fs::File> {
        let f = fs::OpenOptions::new()
            .read(!write)
            .write(write)
            .open(&e.path)
            .ok()?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let m = f.metadata().ok()?;
            if e.guard.split_once('|')?.1 != format!("{}:{}", m.dev(), m.ino()) {
                return None;
            }
        }
        self.matches(e).then_some(f)
    }
}
impl Nodes for System {
    fn matches(&self, e: &Entry) -> bool {
        if e.op == Op::Charge {
            return crate::charge::session(&e.path).as_ref() == Some(&e.guard);
        }
        let Some((_, id)) = e.guard.split_once('|') else {
            return false;
        };
        crate::universal::identity(std::path::Path::new(&e.path))
            .as_deref()
            .ok()
            == Some(id)
    }
    fn mode(&self, path: &str) -> Option<u32> {
        node_mode(path)
    }
    fn read(&self, path: &str) -> String {
        read_trim(path)
    }
    fn chmod(&mut self, e: &Entry, mode: u32) -> bool {
        self.verified(e, false)
            .is_some_and(|file| change_mode(&file, mode))
    }
    fn write(&mut self, e: &Entry, value: &str) -> Option<bool> {
        let mut file = self.verified(e, true)?;
        Some(file.write_all(format!("{value}\n").as_bytes()).is_ok())
    }
}

fn current(io: &impl Nodes, e: &Entry) -> String {
    let raw = io.read(&e.path);
    if e.op == Op::Command {
        crate::mtk::current(e, &raw).unwrap_or_default()
    } else {
        raw
    }
}
fn update(io: &mut impl Nodes, e: &Entry, restore: bool) -> Apply {
    let untouched = if restore {
        Apply::Failed
    } else {
        Apply::Skipped
    };
    if !io.matches(e) {
        return untouched;
    }
    let path = &e.path;
    let Some(mode) = io.mode(path) else {
        return untouched;
    };
    if !restore && mode != e.mode {
        return untouched;
    }
    let value = if restore { &e.value } else { &e.applied };
    let final_mode = if !restore && (e.op == Op::Mode || e.guard.starts_with("kill|")) {
        0
    } else {
        e.mode
    };
    let mut ok = true;
    if e.op != Op::Mode {
        let prior = current(io, e);
        if !restore && prior != e.value {
            return untouched;
        }
        if prior != *value {
            if restore && prior != e.applied {
                return Apply::Failed;
            }
            let changed_mode = mode & 0o200 == 0;
            if changed_mode && (!io.matches(e) || !io.chmod(e, mode | 0o200)) {
                return untouched;
            }
            let write = if io.matches(e) {
                io.write(e, value)
            } else {
                None
            };
            if write.is_none() && !changed_mode {
                return untouched;
            }
            let written = write == Some(true);
            ok = written && current(io, e) == *value;
            if written && !ok && !restore && io.matches(e) {
                // A driver can accept a value but apply a different limit.
                io.write(e, &e.value);
            }
        }
    }
    if !io.matches(e) {
        return Apply::Failed;
    }
    let want = if ok { final_mode } else { e.mode };
    let permissions = io.mode(path) == Some(want)
        || (io.matches(e) && io.chmod(e, want) && io.mode(path) == Some(want));
    (ok && permissions).into()
}
pub fn apply_node(e: &Entry) -> Apply {
    update(&mut System, e, false)
}
pub fn restore_node(e: &Entry) -> bool {
    update(&mut System, e, true) == Apply::Applied
}
fn restore_with(entries: &mut Vec<Entry>, io: &mut impl Nodes) -> bool {
    let mut ok = true;
    entries.retain(|e| {
        if !matches!(e.op, Op::Node | Op::Mode | Op::Command) {
            return true;
        }
        let done = update(io, e, true) == Apply::Applied;
        ok &= done;
        !done
    });
    ok
}
pub fn restore_nodes(entries: &mut Vec<Entry>) -> bool {
    restore_with(entries, &mut System)
}

#[cfg(test)]
mod node_tests {
    use super::*;
    use crate::recovery::tests::sample;
    #[test]
    fn replug_during_read_does_not_chmod() {
        struct Replug(std::cell::Cell<bool>, usize);
        impl Nodes for Replug {
            fn matches(&self, _: &Entry) -> bool {
                self.0.get()
            }
            fn mode(&self, _: &str) -> Option<u32> {
                Some(0o440)
            }
            fn read(&self, _: &str) -> String {
                self.0.set(false);
                "3".into()
            }
            fn chmod(&mut self, _: &Entry, _: u32) -> bool {
                self.1 += 1;
                true
            }
            fn write(&mut self, _: &Entry, _: &str) -> Option<bool> {
                panic!()
            }
        }
        let mut io = Replug(true.into(), 0);
        let e = Entry::new(Op::Charge, "current", "3", 0o440, "5");
        assert_eq!(update(&mut io, &e, false), Apply::Skipped);
        assert_eq!(io.1, 0);
    }
    #[test]
    fn external_change_is_not_owned_or_rolled_back() {
        for value in ["0", "17"] {
            let dir = crate::recovery::tests::dir("foreign-change");
            let s = Store::open(&dir, "id", "boot", true).unwrap();
            let mut io = Sim {
                value: value.into(),
                mode: 0o440,
                fail: false,
                writes: 0,
            };
            let next = Entry::new(Op::Node, "/proc/ppm/enabled", "1", 0o440, "0");
            let mut pending = vec![];
            assert!(run_batch(
                &s,
                Kind::Profile,
                &mut pending,
                vec![sample(), next.clone()],
                |e| {
                    if *e == next {
                        io.value = "1".into();
                    }
                    update(&mut io, e, false)
                },
                |_| panic!("untouched target")
            ));
            assert_eq!(s.session(Kind::Profile).unwrap(), vec![next]);
        }
    }
    #[test]
    fn skip_recovered_and_rollback_failed_blocks() {
        for recovered in [true, false] {
            let root = crate::recovery::tests::dir("batch");
            let mut s = Store::open(&root, "id", "a", true).unwrap();
            s.initialize(|| vec![sample()]).unwrap();
            let good = Entry::new(Op::Node, "/proc/ppm/enabled", "1", 0o644, "0");
            let mut pending = vec![];
            let mut tried = 0;
            let ok = run_batch(
                &s,
                Kind::Profile,
                &mut pending,
                vec![sample(), good.clone()],
                |e| {
                    tried += 1;
                    e == &good
                },
                |_| recovered,
            );
            assert_eq!(ok, recovered);
            assert_eq!(tried, if recovered { 2 } else { 1 });
            assert_eq!(
                pending,
                if recovered {
                    vec![good]
                } else {
                    vec![sample()]
                }
            );
            assert_eq!(s.session(Kind::Profile).unwrap(), pending);
        }
    }
    #[test]
    fn already_stopped_service_is_not_claimed() {
        let dir = crate::recovery::tests::dir("stopped");
        let mut s = Store::open(&dir, "id", "boot", true).unwrap();
        s.initialize(|| vec![sample()]).unwrap();
        let mut pending = vec![];
        let service = Entry::new(
            Op::Service,
            "thermal-not-present-in-test",
            "running",
            0,
            "stopped",
        );
        assert!(!begin(&s, &mut pending, vec![service], |_| panic!()));
        assert!(pending.is_empty());
        assert!(s.session(Kind::Profile).unwrap().is_empty());
    }
    #[test]
    fn interrupted_batch_only_replays_attempted_entries() {
        let dir = crate::recovery::tests::dir("interruption");
        let mut s = Store::open(&dir, "id", "boot", true).unwrap();
        s.initialize(|| vec![sample()]).unwrap();
        let service = Entry::new(Op::Service, "thermal-engine", "running", 0, "stopped");
        let mut pending = vec![];
        assert!(!begin(&s, &mut pending, vec![sample(), service], |_| false));
        drop(s);
        let s = Store::open(&dir, "id", "boot", false).unwrap();
        assert_eq!(s.session(Kind::Profile).unwrap(), vec![sample()]);
    }
    #[test]
    fn foreign_overlay_stays_pending() {
        let mut io = Sim {
            value: "0".into(),
            mode: 0,
            writes: 0,
            fail: false,
        };
        for op in [Op::Mode, Op::Node] {
            let mut e = sample();
            e.op = op;
            e.guard = "node|original".into();
            let mut pending = vec![e];
            assert!(!restore_with(&mut pending, &mut io));
            assert_eq!((io.mode, io.writes, pending.len()), (0, 0, 1));
        }
    }
    #[test]
    fn clamped_charge_rolls_back_on_same_connection() {
        let mut io = Sim {
            value: "2000000".into(),
            mode: 0o440,
            writes: 0,
            fail: false,
        };
        let mut e = Entry::new(Op::Charge, "current", "2000000", 0o440, "5750000");
        e.guard = "plug1".into();
        assert_eq!(update(&mut io, &e, false), Apply::Failed);
        assert_eq!(
            (io.value.as_str(), io.mode, io.writes),
            ("2000000", 0o440, 2)
        );
    }
    #[test]
    fn save_before_apply_and_stop_at_failure() {
        let dir = crate::recovery::tests::dir("apply");
        let mut s = Store::open(&dir, "id", "boot", true).unwrap();
        let mut second = sample();
        second.path = "/proc/ppm/enabled".into();
        s.initialize(|| vec![sample(), second]).unwrap();
        let mut pending = Vec::new();
        assert!(!begin(&s, &mut pending, s.baseline.clone(), |_| {
            assert_eq!(s.load(Kind::Profile).unwrap().unwrap().1, s.baseline);
            false
        }));
        assert_eq!(pending, vec![sample()]);
        assert!(!begin(&s, &mut pending, vec![sample()], |_| panic!()));
    }
    struct Sim {
        value: String,
        mode: u32,
        writes: usize,
        fail: bool,
    }
    impl Nodes for Sim {
        fn matches(&self, e: &Entry) -> bool {
            e.guard != "node|original"
        }
        fn mode(&self, _: &str) -> Option<u32> {
            Some(self.mode)
        }
        fn read(&self, _: &str) -> String {
            self.value.clone()
        }
        fn chmod(&mut self, _: &Entry, m: u32) -> bool {
            self.mode = m;
            true
        }
        fn write(&mut self, e: &Entry, v: &str) -> Option<bool> {
            self.writes += 1;
            if self.fail && e.path.ends_with("boost") {
                return Some(false);
            }
            self.value = if v == "5750000" { "5000000" } else { v }.into();
            Some(true)
        }
    }
    #[test]
    fn restore_values_and_modes() {
        let mut io = Sim {
            value: "0".into(),
            mode: 0o440,
            fail: true,
            writes: 0,
        };
        let mut entries = vec![sample()];
        assert!(!restore_with(&mut entries, &mut io));
        assert_eq!(io.mode, 0o440);
        assert_eq!(io.value, "0");
        io.fail = false;
        assert!(restore_with(&mut entries, &mut io));
        assert_eq!((io.value.as_str(), io.mode), ("37", 0o440));
    }
    #[test]
    fn partial_restore() {
        let mut io = Sim {
            value: "0".into(),
            mode: 0o644,
            fail: true,
            writes: 0,
        };
        let mut other = sample();
        other.path = "second".into();
        other.value = "5".into();
        let mut entries = vec![sample(), other];
        assert!(!restore_with(&mut entries, &mut io));
        assert_eq!(entries, vec![sample()]);
        assert_eq!(io.value, "5");
        // The simulator shares one register. Switch back to the failed node.
        io.value = "0".into();
        io.writes = 0;
        io.fail = false;
        assert!(restore_with(&mut entries, &mut io));
        assert_eq!(io.writes, 1);
    }
}

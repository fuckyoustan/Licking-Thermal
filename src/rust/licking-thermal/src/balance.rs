use crate::recovery::{Entry, Kind, Op, Store};
use crate::util::*;
use std::fs;
use std::io::Write;

trait Nodes {
    fn matches(&self, e: &Entry) -> bool;
    fn mode(&self, path: &str) -> Option<u32>;
    fn read(&self, path: &str) -> String;
    fn chmod(&mut self, path: &str, mode: u32) -> bool;
    fn write(&mut self, path: &str, value: &str) -> bool;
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
pub fn run_batch(
    store: &Store,
    kind: Kind,
    pending: &mut Vec<Entry>,
    entries: Vec<Entry>,
    mut apply: impl FnMut(&Entry) -> bool,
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
        let ok = apply(&entry);
        if !ok && undo(&entry) {
            if journal.write_all(b"-").is_err() {
                pending.push(entry);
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
            warn_once(&entry.path, "write failed, original state restored");
            continue;
        }
        pending.push(entry);
        if !ok {
            return false;
        }
    }
    !pending.is_empty()
}
struct System;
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
    fn chmod(&mut self, path: &str, mode: u32) -> bool {
        change_mode(path, mode)
    }
    fn write(&mut self, path: &str, value: &str) -> bool {
        fs::OpenOptions::new()
            .write(true)
            .open(path)
            .and_then(|mut f| f.write_all(format!("{value}\n").as_bytes()))
            .is_ok()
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
fn update(io: &mut impl Nodes, e: &Entry, restore: bool) -> bool {
    if !io.matches(e) {
        return false;
    }
    let path = &e.path;
    let Some(mode) = io.mode(path) else {
        return false;
    };
    let value = if restore { &e.value } else { &e.applied };
    let final_mode = if !restore && (e.op == Op::Mode || e.guard.starts_with("kill|")) {
        0
    } else {
        e.mode
    };
    let mut ok = true;
    if e.op != Op::Mode {
        let prior = current(io, e);
        if prior != *value {
            if !restore && prior != e.value {
                return false;
            }
            if restore && prior != e.applied {
                return false;
            }
            let writable = mode & 0o200 != 0 || io.chmod(path, mode | 0o200);
            let written = writable && io.matches(e) && io.write(path, value);
            ok = written && current(io, e) == *value;
            if written && !ok && !restore && io.matches(e) {
                // A driver can accept a value but apply a different limit.
                io.write(path, &e.value);
            }
        }
    }
    if !io.matches(e) {
        return false;
    }
    let want = if ok { final_mode } else { e.mode };
    let permissions =
        io.mode(path) == Some(want) || (io.chmod(path, want) && io.mode(path) == Some(want));
    ok && permissions
}
pub fn apply_node(e: &Entry) -> bool {
    update(&mut System, e, false)
}
pub fn restore_node(e: &Entry) -> bool {
    update(&mut System, e, true)
}
fn restore_with(entries: &mut Vec<Entry>, io: &mut impl Nodes) -> bool {
    let mut ok = true;
    entries.retain(|e| {
        if !matches!(e.op, Op::Node | Op::Mode | Op::Command) {
            return true;
        }
        let done = update(io, e, true);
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
        assert!(!update(&mut io, &e, false));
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
        fn chmod(&mut self, _: &str, m: u32) -> bool {
            self.mode = m;
            true
        }
        fn write(&mut self, path: &str, v: &str) -> bool {
            self.writes += 1;
            if self.fail && path.ends_with("boost") {
                return false;
            }
            self.value = if v == "5750000" { "5000000" } else { v }.into();
            true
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

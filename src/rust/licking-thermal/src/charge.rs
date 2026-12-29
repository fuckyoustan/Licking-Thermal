use crate::balance;
use crate::recovery::{Entry, Kind, Op, Store};
use crate::util::{node_mode, read_trim, sorted_entries};
use std::io::Write;
use std::{collections::HashSet, fs, io, path::Path};

fn target(name: &str) -> Option<&'static str> {
    Some(match name {
        "constant_charge_current_max" | "input_current_limit" | "current_max" => "5750000",
        "input_voltage_limit" | "voltage_max" => "12500000",
        "siop_level" => "100",
        "charge_control_limit" => "0",
        "fast_charge" | "boost_mode" | "turbo_mode" | "force_fast_charge" | "fastcharge" => "1",
        _ => return None,
    })
}
pub fn valid(e: &Entry) -> bool {
    e.path.starts_with("/sys/devices/")
        && e.path.contains("/power_supply/")
        && e.value.parse::<u64>().is_ok()
        && target(e.path.rsplit('/').next().unwrap_or_default()) == Some(e.applied.as_str())
}
pub fn session(path: &str) -> Option<String> {
    let dir = Path::new(path).parent()?;
    if read_trim(dir.join("online")) != "1" {
        return None;
    }
    for key in ["charge_session_id", "plug_count"] {
        let id = read_trim(dir.join(key));
        if id.parse::<u64>().is_ok_and(|n| n > 0) {
            let node = crate::universal::identity(Path::new(path)).ok()?;
            return Some(format!("{key}:{id}|{node}"));
        }
    }
    None
}
fn discover() -> Vec<Entry> {
    let mut entries = vec![];
    let mut seen = HashSet::new();
    for supply in sorted_entries("/sys/class/power_supply") {
        let Ok(dir) = fs::canonicalize(supply) else {
            continue;
        };
        let Some(dir) = dir.to_str() else {
            continue;
        };
        if !seen.insert(dir.to_owned()) {
            continue;
        }
        for file in sorted_entries(dir) {
            let Some(value) = file.file_name().and_then(|n| n.to_str()).and_then(target) else {
                continue;
            };
            let Some(path) = file.to_str() else { continue };
            let Some(guard) = session(path) else { continue };
            let Some(mode) = node_mode(path) else {
                continue;
            };
            let original = read_trim(path);
            let mut e = Entry::new(Op::Charge, path, &original, mode, value);
            e.guard = guard;
            if original != value && valid(&e) {
                entries.push(e);
            }
        }
    }
    entries
}

fn restore_each(
    entries: &mut Vec<Entry>,
    mut identify: impl FnMut(&str) -> Option<String>,
    mut restore: impl FnMut(&Entry) -> bool,
) -> (bool, bool) {
    let mut retry = false;
    entries.retain(|e| {
        if identify(&e.path).as_ref() != Some(&e.guard) {
            return true;
        }
        let failed = !restore(e);
        retry |= failed;
        failed
    });
    (entries.is_empty(), !retry && !entries.is_empty())
}

#[derive(Default)]
pub struct Charge {
    pub pending: Vec<Entry>,
    pub manual: bool,
}
impl Charge {
    pub fn start(&mut self, store: &Store) -> bool {
        if self.manual || !self.pending.is_empty() {
            return false;
        }
        let entries = discover();
        let Ok(mut journal) = store.batch(Kind::Charge, &entries) else {
            return false;
        };
        for e in entries {
            if session(&e.path).as_ref() != Some(&e.guard)
                || read_trim(&e.path) != e.value
                || journal.write_all(b"+").is_err()
            {
                return false;
            }
            let ok = balance::apply_node(&e);
            self.pending.push(e);
            if !ok {
                return false;
            }
        }
        true
    }
    pub fn connected(&self) -> bool {
        let mut dirs = HashSet::new();
        self.pending.iter().all(|e| {
            !dirs.insert(Path::new(&e.path).parent()) || session(&e.path).as_ref() == Some(&e.guard)
        })
    }
    pub fn restore(&mut self, store: &Store) -> bool {
        let before = self.pending.len();
        let (done, manual) = restore_each(&mut self.pending, session, |e| {
            let value = read_trim(&e.path);
            (value == e.applied || value == e.value) && balance::restore_node(e)
        });
        let saved = (!done && before == self.pending.len())
            || store.save(Kind::Charge, &self.pending).is_ok();
        self.manual = manual && saved;
        done && saved
    }
}

fn temporary(line: &str) -> bool {
    let Some((path, value)) = line.split_once('|') else {
        return false;
    };
    if value.parse::<i64>().is_err() || path.contains("..") {
        return false;
    }
    let name = path.rsplit('/').next().unwrap_or_default();
    (path.starts_with("/sys/class/power_supply/")
        && (target(name).is_some() || matches!(name, "temp_hot" | "temp_warm")))
        || (path.starts_with("/sys/devices/") && name == "charge_control_limit")
}
pub fn legacy_ready(store: &Store, path: &Path, unresolved: bool) -> io::Result<bool> {
    if !path.try_exists()? {
        return Ok(!unresolved);
    }
    let text = fs::read_to_string(path)?;
    if !text.lines().all(temporary) {
        return Ok(false);
    }
    let marker = store.dir.join("legacy.boot");
    if !marker.try_exists()? {
        store.publish("legacy.boot", format!("{}\n{text}", store.boot).as_bytes())?;
        return Ok(false);
    }
    let record = fs::read_to_string(marker)?;
    let Some((boot, data)) = record.split_once('\n') else {
        return Ok(false);
    };
    let archive = store.dir.join("legacy.archive");
    if unresolved
        || boot.is_empty()
        || boot == store.boot
        || data != text
        || archive.try_exists()?
    {
        return Ok(false);
    }
    fs::rename(path, archive)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn item(name: &str) -> Entry {
        let mut e = Entry::new(Op::Charge, name, "3", 0o440, "5");
        e.guard = "plug1".into();
        e
    }
    #[test]
    fn scan_failure_keeps_restoring() {
        let mut pending = vec![item("scan"), item("current"), item("limit")];
        let mut restored = vec![];
        assert!(
            !restore_each(
                &mut pending,
                |_| Some("plug1".into()),
                |e| {
                    if e.path == "scan" {
                        return false;
                    }
                    restored.push(e.path.clone());
                    true
                }
            )
            .0
        );
        assert_eq!(restored, ["current", "limit"]);
        assert_eq!(pending, [item("scan")]);
    }
    #[test]
    fn charger_replaced() {
        let mut pending = vec![item("current")];
        for guard in [None, Some("plug2".into())] {
            assert_eq!(
                restore_each(&mut pending, |_| guard.clone(), |_| panic!()),
                (false, true)
            );
            assert_eq!(pending.len(), 1);
        }
    }
    #[test]
    fn legacy_backup() {
        let dir = crate::recovery::tests::dir("legacy");
        let legacy = dir.join("chargebackup.txt");
        for boot in ["one", "one", "two"] {
            let store = Store::open(&dir, "id", boot, true).unwrap();
            let text = "/sys/class/power_supply/usb/current_max|42\n";
            if !legacy.exists() {
                fs::write(&legacy, text).unwrap();
            }
            assert_eq!(legacy_ready(&store, &legacy, false).unwrap(), boot == "two");
            assert_eq!(
                fs::read_to_string(if boot == "two" {
                    dir.join("legacy.archive")
                } else {
                    legacy.clone()
                })
                .unwrap(),
                text
            );
        }
    }
    #[test]
    fn unknown_legacy_requires_manual_review() {
        let dir = crate::recovery::tests::dir("manual");
        for boot in ["one", "two"] {
            let store = Store::open(&dir, "id", boot, true).unwrap();
            let path = dir.join("old");
            fs::write(&path, "/data/config|123").unwrap();
            assert!(!legacy_ready(&store, &path, false).unwrap());
            assert!(path.exists());
        }
    }
}

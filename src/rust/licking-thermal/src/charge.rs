use crate::balance;
use crate::recovery::{Entry, Kind, Op, Store};
use crate::util::{collect_files, dedupe, warn_once};
use crate::util::{node_mode, read_trim, sorted_entries};
use std::{collections::HashSet, fs, io, path::Path};
use std::{path::PathBuf, sync::OnceLock};

fn target(name: &str) -> Option<&'static str> {
    Some(match name {
        "constant_charge_current_max" | "input_current_limit" | "current_max" => "5750000",
        "input_voltage_limit" | "voltage_max" => "12500000",
        "siop_level" => "100",
        "charge_control_limit" => "0",
        "temp_warm" | "temp_hot" => "570",
        _ if fast(name) => "1",
        _ => return None,
    })
}
pub fn valid(e: &Entry) -> bool {
    ["/sys/devices/", "/sys/kernel/", "/sys/class/"]
        .iter()
        .any(|p| e.path.starts_with(p))
        && e.value.parse::<u64>().is_ok()
        && target(e.path.rsplit('/').next().unwrap_or_default()) == Some(e.applied.as_str())
}
fn fast(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    [
        "fast_charge",
        "boost_mode",
        "turbo_mode",
        "force_fast_charge",
        "fastcharge",
    ]
    .iter()
    .any(|p| lower.contains(p))
}
fn profile_paths(qcom: bool) -> Vec<&'static str> {
    let mut names = vec!["thermal_limit"];
    if qcom {
        names.push("device/bcl_enabled");
    }
    names
}
pub fn profile_nodes(qcom: bool) -> Vec<Entry> {
    let mut out = vec![];
    let mut seen = HashSet::new();
    for dir in sorted_entries("/sys/class/power_supply") {
        for name in profile_paths(qcom) {
            let Ok(file) = fs::canonicalize(dir.join(name)) else {
                continue;
            };
            let Some(p) = file.to_str() else { continue };
            let original = read_trim(p);
            if !crate::ops::known_node(p)
                || !matches!(original.as_str(), "0" | "1" | "Y" | "N")
                || !seen.insert(p.to_owned())
            {
                continue;
            }
            if let Some(mode) = node_mode(p) {
                out.push(Entry::new(Op::Node, p, &original, mode, ""));
            }
        }
    }
    out
}
fn supply(path: &Path) -> Option<PathBuf> {
    let parent = path.parent()?;
    if let Some(dir) = parent
        .ancestors()
        .find(|d| d.parent().is_some_and(|p| p.ends_with("power_supply")))
    {
        return Some(dir.into());
    }
    let dir = fs::canonicalize(parent.join("power_supply")).ok()?;
    if dir.parent()?.ends_with("power_supply") {
        return Some(dir);
    }
    let mut sources = fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.join("online").is_file());
    let source = sources.next()?;
    sources.next().is_none().then_some(source)
}
pub fn session(path: &str) -> Option<String> {
    let dir = supply(Path::new(path))?;
    if read_trim(dir.join("online")) != "1" {
        return None;
    }
    for key in ["charge_session_id", "plug_count"] {
        let id = read_trim(dir.join(key));
        if id.parse::<u64>().is_ok_and(|n| n > 0) {
            let node = crate::universal::identity(Path::new(path)).ok()?;
            let source = crate::universal::identity(&dir).ok()?;
            return Some(format!("{source}:{key}:{id}|{node}"));
        }
    }
    None
}
fn cached(cache: &OnceLock<Vec<PathBuf>>, scan: impl FnOnce() -> Vec<PathBuf>) -> &[PathBuf] {
    cache.get_or_init(scan)
}
fn scan() -> Vec<PathBuf> {
    let mut paths = vec![];
    for root in ["/sys/kernel", "/sys/class"] {
        collect_files(
            root,
            &|p| p.file_name().and_then(|n| n.to_str()).is_some_and(fast),
            &mut paths,
        );
    }
    collect_files(
        "/sys/devices",
        &|p| p.ends_with("charge_control_limit"),
        &mut paths,
    );
    paths
}
fn discover() -> Vec<Entry> {
    static CACHE: OnceLock<Vec<PathBuf>> = OnceLock::new();
    let mut entries = vec![];
    let mut paths = cached(&CACHE, scan).to_vec();
    for supply in sorted_entries("/sys/class/power_supply") {
        let Ok(dir) = fs::canonicalize(supply) else {
            continue;
        };
        let Some(dir) = dir.to_str() else {
            continue;
        };
        paths.extend(sorted_entries(dir).into_iter().filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .and_then(target)
                .is_some()
        }));
    }
    for file in dedupe(paths) {
        let Ok(file) = fs::canonicalize(file) else {
            continue;
        };
        let Some(value) = file.file_name().and_then(|n| n.to_str()).and_then(target) else {
            continue;
        };
        let Some(path) = file.to_str() else { continue };
        let Some(guard) = session(path) else {
            warn_once(path, "unverified charger session");
            continue;
        };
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
    entries
}
fn guarded(
    e: &Entry,
    now: Option<String>,
    write: impl FnOnce(&Entry) -> balance::Apply,
) -> balance::Apply {
    if now.as_ref() == Some(&e.guard) {
        write(e)
    } else {
        balance::Apply::Skipped
    }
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
        balance::run_batch(
            store,
            Kind::Charge,
            &mut self.pending,
            entries,
            |e| guarded(e, session(&e.path), balance::apply_node),
            balance::restore_node,
        )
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
    #[test]
    fn legacy_supply() {
        for (names, value) in [
            ("temp_warm temp_hot", "570"),
            (
                "constant_charge_current_max input_current_limit current_max",
                "5750000",
            ),
            ("input_voltage_limit voltage_max", "12500000"),
            ("siop_level", "100"),
            ("charge_control_limit", "0"),
            (
                "usb_fast_charge boost_mode turbo_mode force_fast_charge FASTCHARGE",
                "1",
            ),
        ] {
            for name in names.split_whitespace() {
                assert_eq!(target(name), Some(value));
            }
        }
        assert_eq!(profile_paths(false), ["thermal_limit"]);
        assert_eq!(profile_paths(true), ["thermal_limit", "device/bcl_enabled"]);
    }
    #[test]
    fn cached_scan() {
        let mut count = 0;
        let cache = std::sync::OnceLock::new();
        for _ in 0..10 {
            cached(&cache, || {
                count += 1;
                vec![]
            });
        }
        assert_eq!(count, 1);
    }
    #[test]
    fn replug_before_write() {
        let mut writes = 0;
        assert_eq!(
            guarded(&item("old"), Some("plug2".into()), |_| {
                writes += 1;
                balance::Apply::Applied
            }),
            balance::Apply::Skipped
        );
        assert_eq!(writes, 0);
    }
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

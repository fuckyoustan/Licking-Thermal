use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::recovery::{invalid, Entry, Op, Store};
use crate::util::*;
use std::io;

#[derive(PartialEq)]
enum Mount {
    Absent,
    Owned,
    Unknown,
}

fn classify(e: &Entry, count: usize, id: &str) -> Mount {
    match count {
        0 if id == e.value => Mount::Absent,
        1 if id == e.applied => Mount::Owned,
        _ => Mount::Unknown,
    }
}

#[cfg(unix)]
pub fn identity(path: &Path) -> io::Result<String> {
    use std::os::unix::fs::MetadataExt;
    let meta = fs::metadata(path)?;
    Ok(format!("{}:{}", meta.dev(), meta.ino()))
}
#[cfg(not(unix))]
pub fn identity(_: &Path) -> io::Result<String> {
    Err(invalid())
}

fn source(op: Op) -> &'static str {
    if op == Op::Spoof {
        "spoof"
    } else {
        "hal"
    }
}
fn mount_state(store: &Store, e: &Entry) -> Mount {
    let Ok(namespace) = identity(Path::new("/proc/self/ns/mnt")) else {
        return Mount::Unknown;
    };
    if namespace != e.guard {
        return Mount::Unknown;
    }
    let Ok(table) = fs::read_to_string("/proc/self/mountinfo") else {
        return Mount::Unknown;
    };
    let count = table
        .lines()
        .filter(|line| line.split_ascii_whitespace().nth(4) == Some(&e.path))
        .count();
    let Ok(id) = identity(Path::new(&e.path)) else {
        return Mount::Unknown;
    };
    let state = classify(e, count, &id);
    if state == Mount::Owned && identity(&store.dir.join(source(e.op))).ok() != Some(id) {
        return Mount::Unknown;
    }
    state
}

fn release(
    entries: &mut Vec<Entry>,
    mut state: impl FnMut(&Entry) -> Mount,
    mut unmount: impl FnMut(&Entry) -> bool,
) -> bool {
    let mut ok = true;
    entries.retain(|e| {
        if !matches!(e.op, Op::Spoof | Op::Hal) {
            return true;
        }
        let done = match state(e) {
            Mount::Absent => true,
            Mount::Unknown => false,
            Mount::Owned => unmount(e),
        };
        ok &= done;
        !done
    });
    ok
}
pub fn restore_mounts(store: &Store, entries: &mut Vec<Entry>) -> bool {
    release(
        entries,
        |e| mount_state(store, e),
        |e| run("umount", &[&e.path]) && mount_state(store, e) == Mount::Absent,
    )
}

fn service_plan(names: &[String], running: impl Fn(&str) -> bool) -> Vec<Entry> {
    names
        .iter()
        .filter(|n| n.contains("therm") && running(n))
        .map(|n| Entry::new(Op::Service, n, "running", 0, "stopped"))
        .collect()
}
pub fn service_state(name: &str) -> String {
    run_out("getprop", &[&format!("init.svc.{name}")])
        .trim()
        .into()
}
fn control(name: &str, start: bool) -> bool {
    let (from, to, cmd) = if start {
        ("stopped", "running", "ctl.start")
    } else {
        ("running", "stopped", "ctl.stop")
    };
    let before = service_state(name);
    if start && before == to {
        return true;
    }
    if before != from || !run("setprop", &[cmd, name]) {
        return false;
    }
    for _ in 0..10 {
        std::thread::sleep(std::time::Duration::from_millis(50));
        if service_state(name) == to {
            return true;
        }
    }
    false
}
fn restart(entries: &mut Vec<Entry>, mut start: impl FnMut(&str) -> bool) -> bool {
    entries.retain(|e| e.op != Op::Service || !start(&e.path));
    !entries.iter().any(|e| e.op == Op::Service)
}
pub fn restore_services(entries: &mut Vec<Entry>) -> bool {
    restart(entries, |name| control(name, true))
}

pub fn extend_plan(
    store: &Store,
    entries: &mut Vec<Entry>,
    spoof: bool,
    hal: bool,
) -> io::Result<()> {
    for op in [Op::Spoof, Op::Hal] {
        if !(if op == Op::Spoof { spoof } else { hal }) {
            continue;
        }
        let paths: Vec<PathBuf> = if op == Op::Spoof {
            store
                .baseline
                .iter()
                .filter(|e| {
                    e.path
                        .starts_with("/sys/devices/virtual/thermal/thermal_zone")
                        && e.path.ends_with("/temp")
                })
                .map(|e| PathBuf::from(&e.path))
                .collect()
        } else {
            thermal_libs()
        };
        if paths.is_empty() {
            return Err(invalid());
        }
        let namespace = identity(Path::new("/proc/self/ns/mnt"))?;
        let file = store.dir.join(source(op));
        let data = if op == Op::Spoof { "30000\n" } else { "\n" };
        if !file.try_exists()? {
            store.publish(source(op), data.as_bytes())?;
        }
        if !fs::symlink_metadata(&file)?.is_file() || fs::read_to_string(&file)? != data {
            return Err(invalid());
        }
        let src = identity(&file)?;
        for p in paths {
            let mut e = Entry::new(op, p.to_str().ok_or_else(invalid)?, &identity(&p)?, 0, &src);
            e.guard = namespace.clone();
            if mount_state(store, &e) != Mount::Absent {
                return Err(invalid());
            }
            entries.push(e);
        }
    }
    if hal {
        entries.extend(service_plan(thermal_services(), |name| {
            service_state(name) == "running"
        }));
    }
    Ok(())
}
pub fn undo(store: &Store, e: &Entry) -> bool {
    match e.op {
        Op::Spoof | Op::Hal => restore_mounts(store, &mut vec![e.clone()]),
        Op::Service => control(&e.path, true),
        _ => crate::balance::restore_node(e),
    }
}
pub fn apply(store: &Store, e: &Entry) -> bool {
    match e.op {
        Op::Spoof | Op::Hal => {
            mount_state(store, e) == Mount::Absent
                && run(
                    "mount",
                    &[
                        "--bind",
                        &store.dir.join(source(e.op)).to_string_lossy(),
                        &e.path,
                    ],
                )
                && mount_state(store, e) == Mount::Owned
        }
        Op::Service => control(&e.path, false),
        Op::Node | Op::Mode | Op::Command => crate::balance::apply_node(e),
        Op::Charge | Op::Report => false,
    }
}

#[cfg(test)]
mod recovery_tests {
    use super::*;
    fn entry(path: &str) -> Entry {
        Entry::new(Op::Spoof, path, "orig", 0, "source")
    }
    #[test]
    fn partial_mount() {
        let mut pending = vec![entry("A"), entry("B")];
        let mut mounted = Vec::new();
        let applied = pending.iter().all(|e| {
            if e.path == "A" {
                mounted.push(e.path.clone());
                true
            } else {
                false
            }
        });
        assert!(!applied);
        let mut unmounted = Vec::new();
        assert!(release(
            &mut pending,
            |e| if mounted.contains(&e.path) {
                Mount::Owned
            } else {
                Mount::Absent
            },
            |e| {
                unmounted.push(e.path.clone());
                true
            }
        ));
        assert_eq!(unmounted, ["A"]);
        assert!(pending.is_empty());
    }
    #[test]
    fn foreign_mount() {
        let mut pending = vec![entry("A")];
        for (count, id) in [(1, "foreign"), (2, "source"), (0, "source")] {
            assert!(!release(
                &mut pending,
                |e| classify(e, count, id),
                |_| panic!()
            ));
            assert_eq!(pending.len(), 1);
        }
    }
    #[test]
    fn failed_spoof_release() {
        let mut pending = vec![entry("A")];
        assert!(!release(
            &mut pending,
            |e| classify(e, 1, "source"),
            |_| false
        ));
        assert_eq!(pending.len(), 1);
        assert!(release(
            &mut pending,
            |e| classify(e, 0, "orig"),
            |_| panic!()
        ));
    }
    #[test]
    fn services_only_if_previously_running() {
        let mut entries = service_plan(&["thermal.a".into(), "thermal.b".into()], |name| {
            name == "thermal.a"
        });
        let mut restarted = Vec::new();
        assert!(!restart(&mut entries, |name| {
            restarted.push(name.to_string());
            false
        }));
        assert_eq!(restarted, ["thermal.a"]);
        assert!(restart(&mut entries, |_| true));
        assert!(entries.is_empty());
    }
}

fn init_dirs() -> Vec<&'static str> {
    [
        "/system/etc/init",
        "/system_ext/etc/init",
        "/vendor/etc/init",
        "/odm/etc/init",
        "/product/etc/init",
        "/oem/etc/init",
    ]
    .to_vec()
}

/// Collect service names out of `service` lines in /*/etc/init files.
fn init_service_names<F: Fn(&str) -> bool>(predicate: F) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for dir in init_dirs() {
        let Ok(rd) = fs::read_dir(dir) else {
            continue;
        };
        let mut files: Vec<PathBuf> = rd
            .flatten()
            .filter(|e| e.path().is_file())
            .map(|e| e.path())
            .collect();
        files.sort();

        for file in files {
            let text = read_raw(&file);
            for line in text.lines() {
                let trimmed = line.trim();
                if !trimmed.starts_with("service") {
                    continue;
                }
                if !predicate(trimmed) {
                    continue;
                }
                if let Some(name) = trimmed.split_whitespace().nth(1) {
                    if !names.iter().any(|existing| existing == name) {
                        names.push(name.to_string());
                    }
                }
            }
        }
    }
    names
}

fn thermal_services() -> &'static Vec<String> {
    static SERVICES: OnceLock<Vec<String>> = OnceLock::new();
    SERVICES.get_or_init(|| init_service_names(|line| line.contains("therm")))
}

#[cfg(test)]
mod tests {
    use super::is_thermal_lib;

    #[test]
    fn thermal_lib_predicate_matches_hal_libraries() {
        assert!(is_thermal_lib("libthermalhal.so"));
        assert!(is_thermal_lib("thermal-engine"));
        assert!(is_thermal_lib("vendor.qti.hardware.thermal.so"));
        assert!(is_thermal_lib("throttlehal"));
        assert!(!is_thermal_lib("thermal-engine.rc"));
        assert!(!is_thermal_lib("libsurfaceflinger.so"));
    }
}

fn is_thermal_lib(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    (name.contains("thermal") || name.contains("throttl")) && !name.ends_with(".rc")
}

fn thermal_libs() -> Vec<PathBuf> {
    static CACHE: OnceLock<Vec<PathBuf>> = OnceLock::new();
    CACHE
        .get_or_init(|| {
            let predicate = |p: &Path| {
                p.file_name()
                    .map(|n| is_thermal_lib(&n.to_string_lossy()))
                    .unwrap_or_default()
            };
            let mut files = Vec::new();
            for root in [
                "/system/lib",
                "/system/lib64",
                "/vendor/lib",
                "/vendor/lib64",
                "/vendor/bin",
            ] {
                collect_files(root, &predicate, &mut files);
            }
            dedupe(files)
        })
        .clone()
}

/// DISABLE_PANIC block of service.sh.
pub fn panic_scan() {
    let names = [
        "exception-trace",
        "sched_schedstats",
        "tracing_on",
        "log_ecn_error",
        "snapshot_crashdumper",
        "use_spi_crc",
    ];
    let predicate = |p: &Path| {
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        name.contains("panic") || names.contains(&name.as_str())
    };
    let mut files = Vec::new();
    collect_files("/proc/sys", &predicate, &mut files);
    collect_files("/sys", &predicate, &mut files);
    let files = dedupe(files);
    log(
        "INFO",
        &format!(
            "panic_scan: writing 0 to {} panic/tracing related node(s)",
            files.len()
        ),
    );
    for file in files {
        panic_write(&file);
    }
    panic_write(Path::new("/proc/sys/kernel/printk"));
    panic_write(Path::new("/proc/sys/kernel/printk_devkmsg"));
    log("SUCCESS", "panic_scan: done");
}

fn panic_write(path: &Path) {
    if !path.is_file() {
        log(
            "WARNING",
            &format!("panic_scan: {} not found, skip", path.display()),
        );
        return;
    }
    let value = if path.ends_with("printk") {
        "0 0 0 0"
    } else if path.ends_with("printk_devkmsg") {
        "off"
    } else {
        "0"
    };
    add_write_bit(path);
    echo(path, value);
}

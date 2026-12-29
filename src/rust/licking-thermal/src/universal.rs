use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::balance::Apply;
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
    let mut seen = std::collections::HashSet::new();
    names
        .iter()
        .filter(|n| {
            seen.insert(*n)
                && n.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-@".contains(&b))
                && running(n)
        })
        .map(|n| Entry::new(Op::Service, n, "running", 0, "stopped"))
        .collect()
}
pub fn service_state(name: &str) -> String {
    run_out("getprop", &[&format!("init.svc.{name}")])
        .trim()
        .into()
}
const MQ: &str = "miui.mqsas.IMQSNative";
fn control(e: &Entry, start: bool) -> Apply {
    let name = e.path.as_str();
    let (from, to, cmd) = if start {
        ("stopped", "running", "ctl.start")
    } else {
        ("running", "stopped", "ctl.stop")
    };
    let before = service_state(name);
    if start && before == to {
        return Apply::Applied;
    }
    if before != from {
        return Apply::Skipped;
    }
    let sent = if e.guard == "mqsas" {
        run(
            "service",
            &[
                "call",
                MQ,
                "21",
                "i32",
                "1",
                "s16",
                if start { "start" } else { "stop" },
                "i32",
                "1",
                "s16",
                name,
                "s16",
                "/dev/null",
                "i32",
                "1",
            ],
        )
    } else {
        run("setprop", &[cmd, name])
    };
    if !sent {
        return Apply::Failed;
    }
    for _ in 0..10 {
        std::thread::sleep(std::time::Duration::from_millis(50));
        if service_state(name) == to {
            return Apply::Applied;
        }
    }
    Apply::Failed
}
fn restart(entries: &mut Vec<Entry>, mut start: impl FnMut(&Entry) -> bool) -> bool {
    entries.retain(|e| e.op != Op::Service || !start(e));
    !entries.iter().any(|e| e.op == Op::Service)
}
pub fn restore_services(entries: &mut Vec<Entry>) -> bool {
    restart(entries, |e| control(e, true) == Apply::Applied)
}

fn override_state(report: &str) -> Option<String> {
    let field = |key: &str| {
        let mut values = report
            .lines()
            .filter_map(|l| l.trim().strip_prefix(key).map(str::trim));
        let first = values.next()?;
        values.next().is_none().then_some(first)
    };
    let status = field("Thermal Status:")?
        .parse::<u8>()
        .ok()
        .filter(|n| *n <= 6)?;
    match field("IsStatusOverride:")? {
        "false" => Some("reset".into()),
        "true" => Some(status.to_string()),
        _ => None,
    }
}
fn status() -> Option<String> {
    override_state(&run_out("dumpsys", &["thermalservice"]))
}
fn set_override(e: &Entry, restore: bool) -> Apply {
    let (from, to) = if restore {
        (&e.applied, &e.value)
    } else {
        (&e.value, &e.applied)
    };
    let prior = status();
    if restore && prior.as_ref() == Some(to) {
        return Apply::Applied;
    }
    if prior.as_ref() != Some(from) {
        return Apply::Skipped;
    }
    let sent = if to == "reset" {
        run("cmd", &["thermalservice", "reset"])
    } else {
        run("cmd", &["thermalservice", "override-status", to])
    };
    (sent && status().as_ref() == Some(to)).into()
}
pub fn restore_override(entries: &mut Vec<Entry>) {
    entries.retain(|e| e.op != Op::Override || set_override(e, true) != Apply::Applied);
}
pub fn mount_path(op: Op, p: &str) -> bool {
    match op {
        Op::Spoof => p.starts_with("/sys/devices/virtual/thermal/") && p.ends_with("/temp"),
        Op::Hal => {
            ["/system/lib/", "/system/lib64/", "/vendor/"]
                .iter()
                .any(|root| p.starts_with(root))
                && p.rsplit('/').next().is_some_and(is_thermal_lib)
        }
        _ => false,
    }
}
fn mount_source(store: &Store, op: Op) -> io::Result<(String, String)> {
    let namespace = identity(Path::new("/proc/self/ns/mnt"))?;
    let file = store.dir.join(source(op));
    let data = if op == Op::Spoof { "30000\n" } else { "\n" };
    if !file.try_exists()? {
        store.publish(source(op), data.as_bytes())?;
    }
    if !fs::symlink_metadata(&file)?.is_file() || fs::read_to_string(&file)? != data {
        return Err(invalid());
    }
    Ok((namespace, identity(&file)?))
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
                .filter(|e| mount_path(op, &e.path))
                .map(|e| PathBuf::from(&e.path))
                .collect()
        } else {
            thermal_libs()
        };
        if paths.is_empty() {
            continue;
        }
        let Ok((namespace, src)) = mount_source(store, op) else {
            warn_once(source(op), "mount source unavailable");
            continue;
        };
        for p in paths {
            let (Some(path), Ok(id)) = (p.to_str(), identity(&p)) else {
                continue;
            };
            if path.contains([' ', '\\'])
                || path.chars().any(char::is_control)
                || !fs::symlink_metadata(&p).is_ok_and(|m| m.is_file())
            {
                continue;
            }
            let mut e = Entry::new(op, path, &id, 0, &src);
            e.guard = namespace.clone();
            if mount_state(store, &e) != Mount::Absent {
                warn_once(path, "existing or unknown mount");
                continue;
            }
            entries.push(e);
        }
    }
    static MIUI: OnceLock<Vec<String>> = OnceLock::new();
    let init = if hal {
        thermal_services().as_slice()
    } else {
        &[]
    };
    let mut names = init.to_vec();
    if run_out("service", &["check", MQ])
        .trim()
        .ends_with(": found")
    {
        names.extend_from_slice(MIUI.get_or_init(|| {
            init_service_names(|line| {
                let rest = line.trim_start_matches("service").trim_start();
                rest.starts_with("miui") || rest.contains("thermal")
            })
        }));
    }
    for mut e in service_plan(&names, |name| service_state(name) == "running") {
        e.guard = if init.contains(&e.path) {
            "init"
        } else {
            "mqsas"
        }
        .into();
        entries.push(e);
    }
    match status() {
        Some(v) if v != "0" => entries.push(Entry::new(Op::Override, "thermalservice", &v, 0, "0")),
        None => warn_once("thermalservice", "override state unavailable"),
        _ => (),
    }
    Ok(())
}
pub fn undo(store: &Store, e: &Entry) -> bool {
    match e.op {
        Op::Spoof | Op::Hal => restore_mounts(store, &mut vec![e.clone()]),
        Op::Service => control(e, true) == Apply::Applied,
        Op::Override => set_override(e, true) == Apply::Applied,
        _ => crate::balance::restore_node(e),
    }
}
pub fn apply(store: &Store, e: &Entry) -> Apply {
    match e.op {
        Op::Spoof | Op::Hal => {
            if mount_state(store, e) != Mount::Absent {
                return Apply::Skipped;
            }
            (run(
                "mount",
                &[
                    "--bind",
                    &store.dir.join(source(e.op)).to_string_lossy(),
                    &e.path,
                ],
            ) && mount_state(store, e) == Mount::Owned)
                .into()
        }
        Op::Service => control(e, false),
        Op::Override => set_override(e, false),
        Op::Node | Op::Mode | Op::Command => crate::balance::apply_node(e),
        Op::Charge | Op::Report | Op::Vendor | Op::Joyose => Apply::Skipped,
    }
}

#[cfg(test)]
mod recovery_tests {
    use super::*;
    #[test]
    fn legacy_mounts() {
        assert!(is_thermal_lib("thermal-engine"));
        assert!(mount_path(Op::Hal, "/vendor/etc/Thermal.conf"));
        assert!(!mount_path(Op::Hal, "/vendor/etc/thermal.rc"));
        assert!(mount_path(
            Op::Spoof,
            "/sys/devices/virtual/thermal/custom/temp"
        ));
        assert!(!mount_path(
            Op::Spoof,
            "/sys/devices/virtual/thermal/custom/temp2"
        ));
        assert!(!matches!(
            classify(&entry("test"), 1, "other"),
            Mount::Absent
        ));
    }
    #[test]
    fn override_status() {
        assert_eq!(override_state("Thermal Status: 0"), None);
        assert_eq!(
            override_state("IsStatusOverride: false\nThermal Status: 2"),
            Some("reset".into())
        );
        assert_eq!(
            override_state("IsStatusOverride: true\nThermal Status: 2"),
            Some("2".into())
        );
        assert_eq!(
            override_state("IsStatusOverride: true\nThermal Status: 7"),
            None
        );
    }
    #[test]
    fn miui_services() {
        let stops = service_plan(&["miui.agent".into(), "miui.agent".into()], |_| true);
        assert_eq!(stops.len(), 1);
    }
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
            restarted.push(name.path.clone());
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
            for root in ["/system/lib", "/system/lib64", "/vendor"] {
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

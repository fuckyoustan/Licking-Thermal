use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::util::*;

const VIRTUAL_THERMAL: &str = "/sys/devices/virtual/thermal";
const HAL_MOUNT_MARKER: &str = "/data/adb/modules/LickingT/HalMountFallback";

/// apply_policy / MILF & amature policy write: chmod 644 then echo (newline).
pub fn zone_policy(policy: &str) {
    if policy.is_empty() {
        log("INFO", "zone_policy: policy empty, skip");
        return;
    }
    let Ok(rd) = fs::read_dir("/sys/class/thermal") else {
        log("ERROR", "zone_policy: cannot read /sys/class/thermal");
        return;
    };
    log(
        "INFO",
        &format!("zone_policy: applying '{}' to thermal_zone*/policy", policy),
    );
    let mut count = 0usize;
    for entry in rd.flatten() {
        if !entry
            .file_name()
            .to_string_lossy()
            .starts_with("thermal_zone")
        {
            continue;
        }
        let path = entry.path().join("policy");
        if path.is_file() {
            set_mode(&path, 0o644);
            echo(&path, policy);
            count += 1;
        }
    }
    if count == 0 {
        log("WARNING", "zone_policy: no thermal_zone*/policy found");
    } else {
        log(
            "SUCCESS",
            &format!("zone_policy: applied to {} zone(s)", count),
        );
    }
}

fn virtual_thermal_files() -> Vec<PathBuf> {
    let mut files = Vec::new();
    collect_files(VIRTUAL_THERMAL, &|_| true, &mut files);
    files
}

fn virtual_thermal_named(names: &[&str]) -> Vec<PathBuf> {
    virtual_thermal_files()
        .into_iter()
        .filter(|p| {
            p.file_name()
                .map(|n| names.iter().any(|wanted| n == *wanted))
                .unwrap_or(false)
        })
        .collect()
}

/// SweetyFox1
pub fn sweety_fox1() {
    let files = virtual_thermal_files();
    log(
        "INFO",
        &format!(
            "sweety_fox1: chmod 000 on {} file(s) under {}",
            files.len(),
            VIRTUAL_THERMAL
        ),
    );
    if files.is_empty() {
        log("WARNING", "sweety_fox1: no files found under virtual/thermal");
    }
    chmod_bulk(&files, 0o000);
    log("SUCCESS", "sweety_fox1: done");
}

/// SweetyFox2
pub fn sweety_fox2() {
    let dummy = format!("{}/FuckTemp", MODPATH);
    if !is_file(&dummy) {
        write_file(&dummy, "30000\n");
    } else {
        log("INFO", &format!("sweety_fox2: dummy {} already exists", dummy));
    }
    let files = virtual_thermal_named(&["temp"]);
    log(
        "INFO",
        &format!("sweety_fox2: bind-mounting dummy over {} temp file(s)", files.len()),
    );
    if files.is_empty() {
        log("WARNING", "sweety_fox2: no temp files found under virtual/thermal");
    }
    for file in files {
        if let Some(target) = file.to_str() {
            run("mount", &["--bind", &dummy, target]);
        }
    }
    log("SUCCESS", "sweety_fox2: done");
}

/// LolaTaylor
pub fn lola_taylor() {
    let files = virtual_thermal_named(&["mode", "thm_enable"]);
    log(
        "INFO",
        &format!("lola_taylor: disabling {} virtual/thermal control file(s)", files.len()),
    );
    if files.is_empty() {
        log("WARNING", "lola_taylor: no mode/thm_enable file found");
    }
    for file in files {
        let name = file
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        set_mode(&file, 0o644);
        echo(&file, if name == "mode" { "disabled" } else { "0" });
    }
    log("SUCCESS", "lola_taylor: done");
}

/// AliceaFox
pub fn alicea_fox() {
    let files = virtual_thermal_named(&["mode", "thm_enable"]);
    log(
        "INFO",
        &format!("alicea_fox: enabling {} virtual/thermal control file(s)", files.len()),
    );
    if files.is_empty() {
        log("WARNING", "alicea_fox: no mode/thm_enable file found");
    }
    for file in files {
        let name = file
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        echo(&file, if name == "mode" { "enabled" } else { "1" });
        set_mode(&file, 0o444);
    }
    log("SUCCESS", "alicea_fox: done");
}

/// HitomiTanaka1
pub fn hitomi_tanaka1() {
    let files = virtual_thermal_files();
    log(
        "INFO",
        &format!(
            "hitomi_tanaka1: chmod 644 on {} file(s) under {}",
            files.len(),
            VIRTUAL_THERMAL
        ),
    );
    if files.is_empty() {
        log("WARNING", "hitomi_tanaka1: no files found under virtual/thermal");
    }
    chmod_bulk(&files, 0o644);
    log("SUCCESS", "hitomi_tanaka1: done");
}

/// HitomiTanaka2
pub fn hitomi_tanaka2() {
    let files = virtual_thermal_named(&["temp"]);
    log(
        "INFO",
        &format!("hitomi_tanaka2: umounting {} temp file(s)", files.len()),
    );
    if files.is_empty() {
        log("INFO", "hitomi_tanaka2: no temp files found under virtual/thermal");
    }
    for file in files {
        if let Some(target) = file.to_str() {
            run("umount", &[target]);
        }
    }
    log("SUCCESS", "hitomi_tanaka2: done");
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

/// AiUehara (aggressive/amature) and MelenaTara (balance).
pub fn init_thermal(action: &str) -> bool {
    log("INFO", &format!("init_thermal: {} thermal services", action));
    let names = thermal_services();
    if names.is_empty() {
        log("INFO", "init_thermal: no matching thermal service found in init files");
    }
    let succeeded = init_thermal_control(action, &names);
    if succeeded {
        log("SUCCESS", &format!("init_thermal: {} done", action));
    } else {
        log("ERROR", &format!("init_thermal: {} had failed command(s)", action));
    }
    succeeded
}

/// Internal helper: start/stop thermal services. Returns true if all commands succeeded.
fn init_thermal_control(action: &str, names: &[String]) -> bool {
    let mut succeeded = true;
    for name in names {
        let result = if action == "stop" {
            run("setprop", &["ctl.stop", name])
        } else {
            run("setprop", &["ctl.start", name])
        };
        if !result {
            succeeded = false;
        }
    }
    succeeded
}

#[cfg(test)]
mod tests {
    use super::{is_thermal_lib, scan_succeeded};

    #[test]
    fn thermal_lib_predicate_matches_hal_libraries() {
        assert!(is_thermal_lib("libthermalhal.so"));
        assert!(is_thermal_lib("thermal-engine"));
        assert!(is_thermal_lib("vendor.qti.hardware.thermal.so"));
        assert!(is_thermal_lib("throttlehal"));
        assert!(!is_thermal_lib("thermal-engine.rc"));
        assert!(!is_thermal_lib("libsurfaceflinger.so"));
    }

    #[test]
    fn fast_charge_scan_reports_operation_failure() {
        assert!(scan_succeeded(4, 4));
        assert!(!scan_succeeded(4, 5));
    }
}

/// NicoleMurkovski (aggressive/amature) and FunkyTown (balance).
pub fn mqsas(action: &str) -> bool {
    let status = run_out("service", &["check", "miui.mqsas.IMQSNative"]);
    if status.contains("not found") {
        log(
            "INFO",
            "mqsas: miui.mqsas.IMQSNative not found on this ROM, skip",
        );
        return true;
    }
    let names = init_service_names(|line| {
        let rest = line
            .strip_prefix("service")
            .unwrap_or("")
            .trim_start();
        rest.starts_with("miui") || rest.contains("thermal")
    });
    log(
        "INFO",
        &format!(
            "mqsas: {} service(s) via miui.mqsas.IMQSNative ({}), services=[{}]",
            names.len(),
            action,
            names.join(", ")
        ),
    );
    if names.is_empty() {
        log("INFO", "mqsas: no matching miui/thermal service name found");
    }
    let succeeded = mqsas_call_services(action, &names);
    if succeeded {
        log("SUCCESS", &format!("mqsas: {} done", action));
    } else {
        log("ERROR", &format!("mqsas: {} had failed command(s)", action));
    }
    succeeded
}

/// Internal helper: call mqsas service for each service name. Returns true if all calls succeeded.
fn mqsas_call_services(action: &str, names: &[String]) -> bool {
    let mut succeeded = true;
    for name in names {
        if !run(
            "service",
            &[
                "call",
                "miui.mqsas.IMQSNative",
                "21",
                "i32",
                "1",
                "s16",
                action,
                "i32",
                "1",
                "s16",
                name,
                "s16",
                "/dev/null",
                "i32",
                "1",
            ],
        ) {
            succeeded = false;
        }
    }
    succeeded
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

/// AvaAddams
pub fn hal_bind() {
    let dummy = format!("{}/FuckingThermal", MODPATH);
    if !is_file(&dummy) {
        write_file(&dummy, "\n");
    } else {
        log("INFO", &format!("hal_bind: dummy {} already exists", dummy));
    }
    let files = thermal_libs();
    log(
        "INFO",
        &format!("hal_bind: bind-mounting dummy over {} thermal library file(s)", files.len()),
    );
    if files.is_empty() {
        log("WARNING", "hal_bind: no thermal/throttl library file found");
    }
    if hal_bind_mount_dummy(&dummy, &files) {
        write_file(HAL_MOUNT_MARKER, "1\n");
        log("SUCCESS", "hal_bind: done");
    } else {
        log("ERROR", "hal_bind: no thermal library mount succeeded");
    }
}

/// Internal helper: bind-mount dummy over thermal libraries. Returns true if any mount succeeded.
fn hal_bind_mount_dummy(dummy: &str, files: &[PathBuf]) -> bool {
    let mut mounted = false;
    for file in files {
        if let Some(target) = file.to_str() {
            if run("mount", &["--bind", dummy, target]) {
                mounted = true;
            }
        }
    }
    mounted
}

/// EvaAngelina
pub fn hal_umount() -> bool {
    if !is_file(HAL_MOUNT_MARKER) {
        log("INFO", "hal_umount: mount state is not active, skip library scan");
        return true;
    }
    let files = thermal_libs();
    log(
        "INFO",
        &format!("hal_umount: umounting {} thermal library file(s)", files.len()),
    );
    if files.is_empty() {
        log("INFO", "hal_umount: no thermal/throttl library file found");
    }
    let all_unmounted = hal_umount_all(&files);
    if all_unmounted {
        if fs::remove_file(HAL_MOUNT_MARKER).is_err() && is_file(HAL_MOUNT_MARKER) {
            log("ERROR", "hal_umount: could not remove mount marker");
            return false;
        }
        log("SUCCESS", "hal_umount: done");
    } else {
        log("ERROR", "hal_umount: some thermal library mounts could not be removed");
    }
    all_unmounted
}

/// Internal helper: umount thermal libraries. Returns true if all umounts succeeded.
fn hal_umount_all(files: &[PathBuf]) -> bool {
    let mut all_unmounted = true;
    for file in files {
        if let Some(target) = file.to_str() {
            if !run("umount", &[target]) {
                all_unmounted = false;
            }
        }
    }
    all_unmounted
}

/// KitanoMina
pub fn cpu_online() {
    let Ok(rd) = fs::read_dir("/sys/devices/system/cpu") else {
        log("ERROR", "cpu_online: cannot read /sys/devices/system/cpu");
        return;
    };
    let mut cores: Vec<PathBuf> = Vec::new();
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let Some(digits) = name.strip_prefix("cpu") else {
            continue;
        };
        if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let online = entry.path().join("online");
        if online.is_file() {
            cores.push(online);
        }
    }
    cores.sort();
    log(
        "INFO",
        &format!("cpu_online: checking {} core(s) online state", cores.len()),
    );
    let mut woke = 0usize;
    for core in cores {
        if read_trim(&core) == "0" {
            set_mode(&core, 0o644);
            echo(&core, "1");
            woke += 1;
        }
    }
    log(
        "SUCCESS",
        &format!("cpu_online: done ({} offline core(s) brought online)", woke),
    );
}

/// Helper for the fast charge scanner used by the daemon.
fn scan_succeeded(failures_before: usize, failures_after: usize) -> bool {
    failures_before == failures_after
}

pub fn fast_charge_scan(value: &str) -> bool {
    let patterns = [
        "fast_charge",
        "boost_mode",
        "turbo_mode",
        "force_fast_charge",
        "fastcharge",
    ];
    let predicate = |p: &Path| {
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        patterns.iter().any(|pattern| name.contains(pattern))
    };
    let mut files = Vec::new();
    collect_files("/sys/kernel", &predicate, &mut files);
    collect_files("/sys/class", &predicate, &mut files);
    let files = dedupe(files);
    let failures_before = operation_failure_count();
    log(
        "INFO",
        &format!("fast_charge_scan: setting {} node(s) to '{}'", files.len(), value),
    );
    fast_charge_scan_write(&files, value);
    let succeeded = scan_succeeded(failures_before, operation_failure_count());
    if succeeded {
        log("SUCCESS", &format!("fast_charge_scan: done (value={})", value));
    } else {
        log("ERROR", &format!("fast_charge_scan: failed (value={})", value));
    }
    succeeded
}

/// Internal helper: write value to fast charge nodes.
fn fast_charge_scan_write(files: &[PathBuf], value: &str) {
    for file in files {
        put(file, value);
    }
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
        &format!("panic_scan: writing 0 to {} panic/tracing related node(s)", files.len()),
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

/// I/O queue tuning loop of service.sh.
pub fn block_queue() {
    let devices = sorted_entries("/sys/block");
    log(
        "INFO",
        &format!("block_queue: tuning queue for {} block device(s)", devices.len()),
    );
    let mut applied = 0usize;
    let mut missing = 0usize;
    let mut failed = 0usize;
    for device in devices {
        let queue = device.join("queue");
        let nodes = [
            queue.join("iostats"),
            queue.join("rotational"),
            queue.join("add_random"),
            queue.join("iosched").join("slice_idle"),
        ];
        for node in nodes {
            match put_bulk(&node, "0") {
                Ok(_) => applied += 1,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => missing += 1,
                Err(e) => {
                    failed += 1;
                    if failed <= 5 {
                        log(
                            "ERROR",
                            &format!("write {} = '0' failed: {}", node.display(), e),
                        );
                    }
                }
            }
        }
    }
    log(
        "INFO",
        &format!(
            "block_queue: {} write(s) applied, {} missing node(s), {} failed",
            applied, missing, failed
        ),
    );
    log("SUCCESS", "block_queue: done");
}

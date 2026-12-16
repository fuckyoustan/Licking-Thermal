use std::fs;
use std::path::{Path, PathBuf};

use crate::util::*;

const VIRTUAL_THERMAL: &str = "/sys/devices/virtual/thermal";

/// apply_policy / MILF & amature policy write: chmod 644 then echo (newline).
pub fn zone_policy(policy: &str) {
    if policy.is_empty() {
        return;
    }
    let Ok(rd) = fs::read_dir("/sys/class/thermal") else {
        return;
    };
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
        }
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
    for file in virtual_thermal_files() {
        set_mode(&file, 0o000);
    }
}

/// SweetyFox2
pub fn sweety_fox2() {
    let dummy = format!("{}/FuckTemp", MODPATH);
    if !is_file(&dummy) {
        write_file(&dummy, "30000\n");
    }
    for file in virtual_thermal_named(&["temp"]) {
        if let Some(target) = file.to_str() {
            run("mount", &["--bind", &dummy, target]);
        }
    }
}

/// LolaTaylor
pub fn lola_taylor() {
    for file in virtual_thermal_named(&["mode", "thm_enable"]) {
        let name = file
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        set_mode(&file, 0o644);
        echo(&file, if name == "mode" { "disabled" } else { "0" });
    }
}

/// AliceaFox
pub fn alicea_fox() {
    for file in virtual_thermal_named(&["mode", "thm_enable"]) {
        let name = file
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        echo(&file, if name == "mode" { "enabled" } else { "1" });
        set_mode(&file, 0o444);
    }
}

/// HitomiTanaka1
pub fn hitomi_tanaka1() {
    for file in virtual_thermal_files() {
        set_mode(&file, 0o644);
    }
}

/// HitomiTanaka2
pub fn hitomi_tanaka2() {
    for file in virtual_thermal_named(&["temp"]) {
        if let Some(target) = file.to_str() {
            run("umount", &[target]);
        }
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

/// AiUehara (aggressive/amature) and MelenaTara (balance).
pub fn init_thermal(action: &str) {
    let names = init_service_names(|line| line.contains("thermal"));
    for name in names {
        if action == "stop" {
            run("stop", &[&name]);
            run("setprop", &["ctl.stop", &name]);
        } else {
            run("start", &[&name]);
            run("setprop", &["ctl.start", &name]);
        }
    }
}

/// NicoleMurkovski (aggressive/amature) and FunkyTown (balance).
pub fn mqsas(action: &str) {
    let status = run_out("service", &["check", "miui.mqsas.IMQSNative"]);
    if status.contains("not found") {
        return;
    }
    let names = init_service_names(|line| {
        let rest = line
            .strip_prefix("service")
            .unwrap_or("")
            .trim_start();
        rest.starts_with("miui") || rest.contains("thermal")
    });
    for name in names {
        run(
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
                &name,
                "s16",
                "/dev/null",
                "i32",
                "1",
            ],
        );
    }
}

fn thermal_libs() -> Vec<PathBuf> {
    let predicate = |p: &Path| {
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        (name.contains("thermal") || name.contains("throttl")) && !name.ends_with(".rc")
    };
    let mut files = Vec::new();
    for root in ["/system/lib", "/system/lib64", "/vendor"] {
        collect_files(root, &predicate, &mut files);
    }
    dedupe(files)
}

/// AvaAddams
pub fn hal_bind() {
    let dummy = format!("{}/FuckingThermal", MODPATH);
    if !is_file(&dummy) {
        write_file(&dummy, "\n");
    }
    for file in thermal_libs() {
        if let Some(target) = file.to_str() {
            run("mount", &["--bind", &dummy, target]);
        }
    }
}

/// EvaAngelina
pub fn hal_umount() {
    for file in thermal_libs() {
        if let Some(target) = file.to_str() {
            run("umount", &[target]);
        }
    }
}

/// KitanoMina
pub fn cpu_online() {
    let Ok(rd) = fs::read_dir("/sys/devices/system/cpu") else {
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

    for core in cores {
        if read_trim(&core) == "0" {
            set_mode(&core, 0o644);
            echo(&core, "1");
        }
    }
}

/// Helper for the fast charge scanner used by the daemon.
pub fn fast_charge_scan(value: &str) {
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
    for file in dedupe(files) {
        put(&file, value);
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
    for file in dedupe(files) {
        panic_write(&file);
    }
    panic_write(Path::new("/proc/sys/kernel/printk"));
    panic_write(Path::new("/proc/sys/kernel/printk_devkmsg"));
}

fn panic_write(path: &Path) {
    if !path.is_file() {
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
    for device in sorted_entries("/sys/block") {
        let queue = device.join("queue");
        put(queue.join("iostats"), "0");
        put(queue.join("rotational"), "0");
        put(queue.join("add_random"), "0");
        put(queue.join("iosched").join("slice_idle"), "0");
    }
}

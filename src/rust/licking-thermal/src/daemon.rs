use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::chip::{self, Caps};
use crate::universal;
use crate::util::*;
use crate::{aggressive, amature, balance};

const CONF: &str = "/data/adb/modules/LickingT/thermal.conf";
const ZPOLICY: &str = "/data/adb/modules/LickingT/zpolicy";
const STATE_FILE: &str = "/data/adb/modules/LickingT/CurrentState";
const APP_CONFIGS: &str = "/data/adb/modules/LickingT/AppConfigs.txt";
const PORN_CATEGORIES: &str = "/data/adb/modules/LickingT/PornArchive/PornCategories.txt";
const MODULE_PROP: &str = "/data/adb/modules/LickingT/module.prop";
const PIDFILE: &str = "/data/adb/modules/LickingT/daemon.pid";
const CHARGE_BACKUP: &str = "/data/adb/modules/LickingT/chargebackup.txt";
const HAL_STATE: &str = "/data/adb/modules/LickingT/CurrentHalState";
const AGGHAL_STATE: &str = "/data/adb/modules/LickingT/CurrentAggHalState";

fn conf_get(key: &str) -> Option<String> {
    let text = fs::read_to_string(CONF).ok()?;
    for line in text.lines() {
        let line = line.trim();
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        if k.trim() == key {
            return Some(v.trim().trim_matches('"').trim_matches('\'').to_string());
        }
    }
    None
}

fn notify(title: &str, message: &str) {
    let command = format!(
        "cmd notification post -S bigtext -t 'Licking Thermal 💦' '{}' '{}'",
        title, message
    );
    run("su", &["-lp", "2000", "-c", &command]);
}

fn extract_package(component: &str) -> String {
    let component = component.trim();
    match component.find('/') {
        Some(slash) => component[..slash].trim().to_string(),
        None => component.to_string(),
    }
}

fn foreground_package() -> String {
    let out = run_out("dumpsys", &["activity", "activities"]);
    for line in out.lines() {
        let trimmed = line.trim();
        for marker in ["topResumedActivity=", "mResumedActivity:"] {
            if let Some(pos) = trimmed.find(marker) {
                let rest = &trimmed[pos + marker.len()..];
                for token in rest.split_whitespace() {
                    if token.contains('/') && !token.starts_with('{') {
                        return extract_package(token);
                    }
                }
            }
        }
    }
    let top = run_out("dumpsys", &["activity", "top"]);
    for line in top.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("ACTIVITY ") {
            if let Some(component) = rest.split_whitespace().next() {
                let package = extract_package(component);
                if !package.is_empty() {
                    return package;
                }
            }
        }
    }
    String::new()
}

fn recent_packages() -> Vec<String> {
    let output = run_out("dumpsys", &["activity", "recents"]);
    let mut packages: Vec<String> = Vec::new();
    for line in output.lines() {
        if let Some(pos) = line.find("realActivity=") {
            let tail = &line[pos + "realActivity=".len()..];
            if let Some(component) = tail.split_whitespace().next() {
                let package = extract_package(component);
                if !package.is_empty() && !packages.contains(&package) {
                    packages.push(package);
                }
            }
        }
    }
    packages
}

/// Ordered candidate list: foreground app first, then recents most-recent-first.
fn active_packages() -> Vec<String> {
    let mut packages: Vec<String> = Vec::new();
    let foreground = foreground_package();
    if !foreground.is_empty() {
        packages.push(foreground);
    }
    for package in recent_packages() {
        if !packages.contains(&package) {
            packages.push(package);
        }
    }
    packages
}

fn find_app_config(package: &str) -> Option<(String, String, String, String)> {
    let text = fs::read_to_string(APP_CONFIGS).ok()?;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut fields = line.split(':');
        let pkg = fields.next().unwrap_or("");
        if pkg != package {
            continue;
        }
        let hal = fields.next().unwrap_or("").to_string();
        let policy = fields.next().unwrap_or("").to_string();
        let zone = fields.next().unwrap_or("").to_string();
        let agghal = fields.next().unwrap_or("").to_string();
        return Some((hal, policy, zone, agghal));
    }
    None
}

fn is_porn(package: &str) -> bool {
    fs::read_to_string(PORN_CATEGORIES)
        .map(|text| text.lines().any(|line| line.trim() == package))
        .unwrap_or(false)
}

fn strip_bracket_prefix(value: &str) -> &str {
    if !value.starts_with('[') {
        return value;
    }
    match value.find(']') {
        Some(index) => value[index + 1..].trim_start_matches([' ', '\t']),
        None => value,
    }
}

fn update_description() {
    let state = read_trim(STATE_FILE);
    let target = match state.as_str() {
        "Horny" => "[ ✨ Running ] ",
        "NotHorny" => "[ 😴 Balance Mode ] ",
        _ => "[ ❌ Not Working ] ",
    };

    let text = match fs::read_to_string(MODULE_PROP) {
        Ok(text) => text,
        Err(_) => return,
    };

    let mut lines: Vec<String> = text.split('\n').map(|l| l.to_string()).collect();
    let mut changed = false;

    for line in lines.iter_mut() {
        let Some(rest) = line.strip_prefix("description=") else {
            continue;
        };
        let cleaned = strip_bracket_prefix(rest);
        let new_line = format!("description={}{}", target, cleaned);
        if *line != new_line {
            *line = new_line;
            changed = true;
        }
    }

    if changed {
        write_file(MODULE_PROP, &lines.join("\n"));
    }
}

fn power_supply_patterns(names: &[&str]) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    let dirs: Vec<PathBuf> = crate::ops::power_supply_dirs();
    for name in names {
        for dir in dirs.iter() {
            let path = dir.join(name);
            if path.is_file() {
                out.push(path);
            }
        }
    }
    out
}

fn apply_and_backup(backup: &Path, target: &str, nodes: &[PathBuf]) {
    for node in nodes {
        if !node.is_file() {
            continue;
        }
        let original = read_raw(node);
        let original = original.trim_end_matches('\n').trim_end_matches('\r');
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(backup) {
            let _ = writeln!(file, "{}|{}", node.to_string_lossy(), original);
        }
        set_mode(node, 0o666);
        echo(node, target);
        set_mode(node, 0o644);
    }
}

fn restore_backup(backup: &Path) {
    let text = read_raw(backup);
    for line in text.lines() {
        let Some((node, value)) = line.split_once('|') else {
            continue;
        };
        if value.is_empty() {
            continue;
        }
        let path = Path::new(node);
        if !path.is_file() {
            continue;
        }
        set_mode(path, 0o666);
        echo(path, value);
        set_mode(path, 0o664);
    }
    let _ = fs::remove_file(backup);
}

fn fast_charge_on(limit_charge: &[PathBuf]) {
    let current = power_supply_patterns(&[
        "constant_charge_current_max",
        "input_current_limit",
        "charge_control_limit",
        "current_max",
    ]);
    let voltage = power_supply_patterns(&["input_voltage_limit", "voltage_max"]);
    let siop = power_supply_patterns(&["siop_level"]);
    let temperature = power_supply_patterns(&["temp_warm", "temp_hot"]);

    let backup = Path::new(CHARGE_BACKUP);
    write_file(backup, "");

    apply_and_backup(backup, "5750000", &current);
    apply_and_backup(backup, "12500000", &voltage);
    apply_and_backup(backup, "100", &siop);
    apply_and_backup(backup, "570", &temperature);

    for node in limit_charge {
        put(node, "0");
    }
    universal::fast_charge_scan("1");
}

fn fast_charge_off(limit_charge: &[PathBuf]) {
    restore_backup(Path::new(CHARGE_BACKUP));
    for node in limit_charge {
        put(node, "1");
    }
    universal::fast_charge_scan("0");
}

fn charge_control_limit_nodes() -> Vec<PathBuf> {
    let predicate = |p: &Path| p.file_name().map(|n| n == "charge_control_limit").unwrap_or(false);
    let mut files = Vec::new();
    collect_files("/sys/devices", &predicate, &mut files);
    files
}

pub fn run_daemon() {
    let mypid = std::process::id().to_string();

    let old_pid = read_trim(PIDFILE);
    if !old_pid.is_empty() && old_pid != mypid && is_alive(&old_pid) {
        run("kill", &["-9", &old_pid]);
    }
    write_file(PIDFILE, format!("{}\n", mypid));

    while run_out("getprop", &["sys.boot_completed"]).trim().is_empty() {
        sleep(7);
    }
    log("service", "SUCCESS", "Boot completed detected");

    let mut mode = conf_get("MODE").unwrap_or_else(|| "auto".to_string());
    let mut hal = conf_get("HAL").unwrap_or_else(|| "0".to_string());
    let mut charge = conf_get("Charge").unwrap_or_else(|| "0".to_string());

    for file in [
        "/data/vendor/thermal/config",
        "/data/vendor/thermal/thermal.dump",
        "/data/vendor/thermal/thermal_history.dump",
    ] {
        let _ = fs::remove_file(file);
    }

    log("service", "INFO", &format!("Daemon started (PID: {})", mypid));
    write_file(STATE_FILE, "NotHorny\n");

    universal::block_queue();

    let global_policy = read_trim(ZPOLICY);
    if !global_policy.is_empty() {
        universal::zone_policy(&global_policy);
    }

    if conf_get("DISABLE_PANIC").as_deref() == Some("1") {
        universal::panic_scan();
    }

    let limits = charge_control_limit_nodes();
    let caps: Caps = chip::detect();

    sleep(10);

    let mut thermal_disabled = false;
    let mut fast_charge = false;
    let mut current_package = String::new();

    loop {
        if let Some(value) = conf_get("MODE") {
            mode = value;
        }
        if let Some(value) = conf_get("HAL") {
            hal = value;
        }
        if let Some(value) = conf_get("Charge") {
            charge = value;
        }
        if charge.is_empty() {
            charge = "0".to_string();
        }

        let global_policy = read_trim(ZPOLICY);
        let global_zone = conf_get("ZONE").unwrap_or_default();
        let global_agghal = conf_get("AggHal").unwrap_or_default();

        let mut use_hal = hal.clone();
        let mut use_policy = global_policy.clone();
        let mut use_zone = if global_zone.is_empty() {
            "1".to_string()
        } else {
            global_zone
        };
        let mut use_agghal = if global_agghal.is_empty() {
            "0".to_string()
        } else {
            global_agghal
        };

        let battery_status = read_trim("/sys/class/power_supply/battery/status");
        let mut target_horny = false;
        let mut active_package = String::new();

        if mode == "auto" {
            let apps = active_packages();
            for package in &apps {
                if let Some((app_hal, app_policy, app_zone, app_agghal)) =
                    find_app_config(package)
                {
                    target_horny = true;
                    active_package = package.clone();
                    if !app_hal.is_empty() {
                        use_hal = app_hal;
                    }
                    if !app_policy.is_empty() {
                        use_policy = app_policy;
                    }
                    if !app_zone.is_empty() {
                        use_zone = app_zone;
                    }
                    if !app_agghal.is_empty() {
                        use_agghal = app_agghal;
                    }
                    break;
                }
            }
            if !target_horny {
                for package in &apps {
                    if is_porn(package) {
                        target_horny = true;
                        active_package = package.clone();
                        break;
                    }
                }
            }
        } else if mode == "static" {
            target_horny = true;
            active_package = "STATIC".to_string();
        }

        if mode == "auto" {
            let charging = charge == "1" && battery_status == "Charging";
            if charging && !fast_charge {
                fast_charge_on(&limits);
                notify(
                    "FastCharge",
                    "⚡ Fast Charge Enabled: turn off temp for better current",
                );
                log("service", "SUCCESS", "Fast Charge Enabled");
                fast_charge = true;
            } else if !charging && fast_charge {
                fast_charge_off(&limits);
                notify(
                    "FastCharge",
                    "🔋 Fast Charge Disabled: Restoring normal thermal state.",
                );
                log("service", "SUCCESS", "Fast Charge Disabled");
                fast_charge = false;
            }
        }

        if target_horny {
            if !thermal_disabled || current_package != active_package {
                write_file(STATE_FILE, "Horny");
                current_package = active_package.clone();
                universal::zone_policy(&use_policy);
                write_file(HAL_STATE, format!("{}\n", use_hal));
                write_file(AGGHAL_STATE, format!("{}\n", use_agghal));

                if use_hal == "1" {
                    aggressive::run(&caps, &use_policy, &use_zone);
                    notify(
                        "Tag",
                        &format!("🚀 Aggressive mode Apply for {}", active_package),
                    );
                    log(
                        "service",
                        "SUCCESS",
                        &format!("Aggressive mode applied for {}", active_package),
                    );
                } else {
                    amature::run(&caps, &use_policy, &use_zone);
                    notify(
                        "Tag",
                        &format!("🤡 Amature mode Apply for {}", active_package),
                    );
                    log(
                        "service",
                        "SUCCESS",
                        &format!("Amature mode applied for {}", active_package),
                    );
                }

                thermal_disabled = true;
                sleep(3);
            }
        } else if thermal_disabled {
            write_file(STATE_FILE, "NotHorny");
            current_package.clear();
            balance::run(&caps);
            notify("Tag", "😴 Normal mode Apply");
            log("service", "SUCCESS", "Normal mode applied");
            thermal_disabled = false;
            let _ = fs::remove_file(HAL_STATE);
            sleep(3);
        }

        update_description();
        sleep(7);
    }
}

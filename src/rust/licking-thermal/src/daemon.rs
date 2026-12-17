use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::aggressive;
use crate::amature;
use crate::balance;
use crate::chip;
use crate::universal;
use crate::util::*;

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

fn conf_get(key: &str) -> String {
    let text = fs::read_to_string(CONF).unwrap_or_default();
    for line in text.lines() {
        let line = line.trim();
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        if k.trim() == key {
            return v.trim().trim_matches('"').trim_matches('\'').to_string();
        }
    }
    String::new()
}

fn notify(title: &str, msg: &str) {
    log("INFO", &format!("notify: '{}' / '{}'", title, msg));
    run(
        "su",
        &[
            "-lp",
            "2000",
            "-c",
            &format!(
                "cmd notification post -S bigtext -t 'Licking Thermal 💦' '{}' '{}'",
                title, msg
            ),
        ],
    );
}

fn extract_package(raw: &str) -> String {
    raw.trim()
        .trim_start_matches(['{', ' '])
        .split('/')
        .next()
        .unwrap_or("")
        .trim_end_matches(['}', ' '])
        .trim()
        .to_string()
}

fn foreground_package() -> String {
    let dump = run_out("dumpsys", &["activity", "activities"]);
    for line in dump.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("topResumedActivity=") || trimmed.starts_with("mResumedActivity:") {
            if let Some(token) = trimmed
                .split_whitespace()
                .find(|t| t.contains('/') && !t.starts_with('{'))
            {
                let pkg = extract_package(token);
                if !pkg.is_empty() {
                    return pkg;
                }
            }
        }
    }
    let top = run_out("dumpsys", &["activity", "top"]);
    for line in top.lines() {
        if let Some(rest) = line.trim().strip_prefix("ACTIVITY ") {
            let pkg = extract_package(rest);
            if !pkg.is_empty() {
                return pkg;
            }
        }
    }
    String::new()
}

fn recent_packages() -> Vec<String> {
    let dump = run_out("dumpsys", &["activity", "recents"]);
    let mut out: Vec<String> = Vec::new();
    for line in dump.lines() {
        if let Some(idx) = line.find("realActivity=") {
            let pkg = extract_package(&line[idx + "realActivity=".len()..]);
            if !pkg.is_empty() && !out.iter().any(|existing| existing == &pkg) {
                out.push(pkg);
            }
        }
    }
    out
}

fn active_packages() -> Vec<String> {
    let mut out = Vec::new();
    let fg = foreground_package();
    if !fg.is_empty() {
        out.push(fg.clone());
        log("INFO", &format!("app scan: foreground app = '{}'", fg));
    } else {
        log("INFO", "app scan: no foreground app detected");
    }
    let recents = recent_packages();
    log(
        "INFO",
        &format!("app scan: {} recent app(s): [{}]", recents.len(), recents.join(", ")),
    );
    for pkg in recents {
        if !out.iter().any(|existing| existing == &pkg) {
            out.push(pkg);
        }
    }
    out
}

/// AppConfigs.txt lines: `package:hal:policy:zone:agghal`
fn find_app_config(package: &str) -> Option<(String, String, String, String)> {
    let text = fs::read_to_string(APP_CONFIGS).unwrap_or_default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split(':').collect();
        if parts.len() >= 5 && parts[0].trim() == package {
            let cfg = (
                parts[1].trim().to_string(),
                parts[2].trim().to_string(),
                parts[3].trim().to_string(),
                parts[4].trim().to_string(),
            );
            log(
                "INFO",
                &format!(
                    "app config: exact match for '{}' (hal='{}' policy='{}' zone='{}' agghal='{}')",
                    package, cfg.0, cfg.1, cfg.2, cfg.3
                ),
            );
            return Some(cfg);
        }
    }
    None
}

fn is_porn(package: &str) -> bool {
    let text = fs::read_to_string(PORN_CATEGORIES).unwrap_or_default();
    for line in text.lines() {
        if line.trim() == package {
            log("INFO", &format!("app filter: '{}' matches PornCategories", package));
            return true;
        }
    }
    false
}

fn strip_bracket_prefix(rest: &str) -> String {
    let rest = rest.trim();
    if rest.starts_with('[') {
        if let Some(idx) = rest.find(']') {
            return rest[idx + 1..].trim_start_matches([' ', '\t']).to_string();
        }
    }
    rest.to_string()
}

fn update_description() {
    let state = read_trim(STATE_FILE);
    let target = match state.as_str() {
        "Horny" => "[ ✨ Running ] ",
        "NotHorny" => "[ 😴 Balance Mode ] ",
        _ => "[ ❌ Not Working ] ",
    };

    let Ok(text) = fs::read_to_string(MODULE_PROP) else {
        log("ERROR", "description: cannot read module.prop");
        return;
    };
    let mut changed = false;
    let mut lines: Vec<String> = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("description=") {
            let cleaned = strip_bracket_prefix(rest);
            let new_line = format!("description={}{}", target, cleaned);
            if new_line != line {
                log(
                    "INFO",
                    &format!("description: '{}' -> '{}'", line, new_line),
                );
                changed = true;
                lines.push(new_line);
            } else {
                lines.push(line.to_string());
            }
        } else {
            lines.push(line.to_string());
        }
    }
    if changed {
        write_file(MODULE_PROP, lines.join("\n"));
    } else {
        log("INFO", "description: already up to date, no change");
    }
}

fn power_supply_patterns(names: &[&str]) -> Vec<PathBuf> {
    crate::ops::power_supply_dirs()
        .into_iter()
        .filter(|dir| names.iter().any(|name| dir.join(name).is_file()))
        .collect()
}

fn apply_and_backup(backup: &Path, target: &str, nodes: &[PathBuf]) {
    for node in nodes {
        let orig = read_raw(node).trim_end_matches(['\n', '\r']).to_string();
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(backup) {
            let _ = writeln!(f, "{}|{}", node.display(), orig);
        }
        set_mode(node, 0o666);
        echo(node, target);
    }
}

fn restore_backup() {
    let text = read_raw(CHARGE_BACKUP);
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some((node, val)) = line.split_once('|') {
            if val.is_empty() {
                continue;
            }
            let path = Path::new(node);
            set_mode(path, 0o666);
            echo(path, val);
            set_mode(path, 0o664);
        }
    }
    if fs::remove_file(CHARGE_BACKUP).is_ok() {
        log("INFO", "fast charge: backup file removed");
    }
}

fn fast_charge_on(limit_charge: &[PathBuf]) {
    log("INFO", "fast charge: enabling");
    let current = power_supply_patterns(&[
        "constant_charge_current_max",
        "input_current_limit",
        "charge_control_limit",
        "current_max",
    ]);
    let voltage = power_supply_patterns(&["input_voltage_limit", "voltage_max"]);
    let siop = power_supply_patterns(&["siop_level"]);
    let temperature = power_supply_patterns(&["temp_warm", "temp_hot"]);
    log(
        "INFO",
        &format!(
            "fast charge: nodes current={} voltage={} siop={} temperature={}",
            current.len(),
            voltage.len(),
            siop.len(),
            temperature.len()
        ),
    );
    write_file(CHARGE_BACKUP, "");
    apply_and_backup(Path::new(CHARGE_BACKUP), "5750000", &current);
    apply_and_backup(Path::new(CHARGE_BACKUP), "12500000", &voltage);
    apply_and_backup(Path::new(CHARGE_BACKUP), "100", &siop);
    apply_and_backup(Path::new(CHARGE_BACKUP), "570", &temperature);
    for node in limit_charge {
        put(node, "0");
    }
    universal::fast_charge_scan("1");
    log("SUCCESS", "fast charge: enabled");
}

fn fast_charge_off(limit_charge: &[PathBuf]) {
    log("INFO", "fast charge: disabling, restoring backup");
    restore_backup();
    for node in limit_charge {
        put(node, "1");
    }
    universal::fast_charge_scan("0");
    log("SUCCESS", "fast charge: disabled");
}

fn charge_control_limit_nodes() -> Vec<PathBuf> {
    let mut out = Vec::new();
    collect_files("/sys/devices", &|p: &Path| {
        p.file_name().map(|n| n == "charge_control_limit").unwrap_or(false)
    }, &mut out);
    out
}

pub fn run_daemon() {
    set_tag("service");
    let mypid = std::process::id().to_string();

    if is_file(PIDFILE) {
        let old = read_trim(PIDFILE);
        if !old.is_empty() && old != mypid && is_alive(&old) {
            log("INFO", &format!("daemon: killing old instance (PID {})", old));
            run("kill", &["-9", &old]);
        }
    }
    write_file(PIDFILE, format!("{}\n", mypid));

    while run_out("getprop", &["sys.boot_completed"]).trim().is_empty() {
        log("INFO", "daemon: waiting for boot completion");
        sleep(7);
    }
    log("SUCCESS", "Boot completed detected");

    let mut mode = {
        let m = conf_get("MODE");
        if m.is_empty() {
            log("INFO", "daemon: MODE not set in thermal.conf, default 'auto'");
            "auto".to_string()
        } else {
            m
        }
    };
    let hal = conf_get("HAL");
    let mut charge = conf_get("Charge");
    log(
        "INFO",
        &format!(
            "daemon: initial config MODE='{}' HAL='{}' Charge='{}'",
            mode, hal, charge
        ),
    );

    for path in [
        "/data/vendor/thermal/config",
        "/data/vendor/thermal/thermal.dump",
        "/data/vendor/thermal/thermal_history.dump",
    ] {
        if fs::remove_file(path).is_ok() {
            log("INFO", &format!("daemon: removed {}", path));
        }
    }

    log("INFO", &format!("daemon: started (PID {})", mypid));
    write_file(STATE_FILE, "NotHorny\n");

    universal::block_queue();

    let global_policy = read_trim(ZPOLICY);
    if !global_policy.is_empty() {
        log("INFO", &format!("daemon: zpolicy='{}', applying", global_policy));
        universal::zone_policy(&global_policy);
    } else {
        log("INFO", "daemon: zpolicy empty, skip");
    }

    if conf_get("DISABLE_PANIC") == "1" {
        log("INFO", "daemon: DISABLE_PANIC=1, running panic scan");
        universal::panic_scan();
    } else {
        log("INFO", "daemon: DISABLE_PANIC != 1, skip panic scan");
    }

    let limit_charge = charge_control_limit_nodes();
    log(
        "INFO",
        &format!(
            "daemon: {} charge_control_limit node(s) found",
            limit_charge.len()
        ),
    );

    let caps = chip::detect();
    log("INFO", &format!("daemon: using chip {}", caps.describe()));

    log("INFO", "daemon: initial sleep 10");
    sleep(10);

    let mut thermal_disabled = false;
    let mut current_package = String::new();

    set_tag("service");
    loop {
        log(
            "INFO",
            &format!("--- loop iteration (state={} mode={}) ---", read_trim(STATE_FILE), mode),
        );

        mode = {
            let m = conf_get("MODE");
            if m.is_empty() { "auto".to_string() } else { m }
        };
        let hal = conf_get("HAL");
        charge = conf_get("Charge");
        if charge.is_empty() {
            charge = "0".to_string();
        }
        let global_policy = read_trim(ZPOLICY);
        let global_zone = conf_get("ZONE");
        let global_agghal = conf_get("AggHal");
        let use_hal = hal.clone();
        let use_policy = global_policy.clone();
        let use_zone = if global_zone.is_empty() { "1".to_string() } else { global_zone };
        let use_agghal = if global_agghal.is_empty() { "0".to_string() } else { global_agghal };
        log(
            "INFO",
            &format!(
                "config: MODE='{}' HAL='{}' Charge='{}' policy='{}' zone='{}' agghal='{}'",
                mode, use_hal, charge, use_policy, use_zone, use_agghal
            ),
        );

        let battery_status = read_trim("/sys/class/power_supply/battery/status");
        log("INFO", &format!("battery status: '{}'", battery_status));

        let mut target_horny = false;
        let mut active_package = String::new();
        let mut use_hal = use_hal.clone();
        let mut use_policy = use_policy.clone();
        let mut use_zone = use_zone.clone();
        let mut use_agghal = use_agghal.clone();

        if mode == "auto" {
            let apps = active_packages();
            'outer: for package in apps.clone() {
                if let Some((cfg_hal, cfg_policy, cfg_zone, cfg_agghal)) =
                    find_app_config(&package)
                {
                    target_horny = true;
                    active_package = package.clone();
                    if !cfg_hal.is_empty() {
                        use_hal = cfg_hal;
                    }
                    if !cfg_policy.is_empty() {
                        use_policy = cfg_policy;
                    }
                    if !cfg_zone.is_empty() {
                        use_zone = cfg_zone;
                    }
                    if !cfg_agghal.is_empty() {
                        use_agghal = cfg_agghal;
                    }
                    break 'outer;
                }
                if is_porn(&package) {
                    target_horny = true;
                    active_package = package.clone();
                    break 'outer;
                }
            }
            if !target_horny {
                log("INFO", "app scan: no configured/listed app active, target=NotHorny");
            }
        } else {
            log("INFO", "mode=static: target=Horny (STATIC)");
            target_horny = true;
            active_package = "STATIC".to_string();
        }

        log(
            "INFO",
            &format!(
                "decision: target_horny={} active_package='{}' hal='{}' policy='{}' zone='{}' agghal='{}'",
                target_horny, active_package, use_hal, use_policy, use_zone, use_agghal
            ),
        );

        if mode == "auto" {
            let charging = charge == "1" && battery_status == "Charging";
            static FAST_CHARGE_STATE: std::sync::atomic::AtomicBool =
                std::sync::atomic::AtomicBool::new(false);
            let was_charging = FAST_CHARGE_STATE.load(std::sync::atomic::Ordering::Relaxed);
            if charging && !was_charging {
                fast_charge_on(&limit_charge);
                notify(
                    "Fast Charge",
                    "⚡ Fast Charge Enabled: turn off temp for better current",
                );
                log("SUCCESS", "Fast Charge Enabled");
                FAST_CHARGE_STATE.store(true, std::sync::atomic::Ordering::Relaxed);
            } else if !charging && was_charging {
                fast_charge_off(&limit_charge);
                notify(
                    "Fast Charge",
                    "🔋 Fast Charge Disabled: Restoring normal thermal state.",
                );
                log("SUCCESS", "Fast Charge Disabled");
                FAST_CHARGE_STATE.store(false, std::sync::atomic::Ordering::Relaxed);
            }
        }

        if target_horny && (!thermal_disabled || current_package != active_package) {
            log(
                "INFO",
                &format!(
                    "transition: applying horny mode for '{}' (thermal_disabled={})",
                    active_package, thermal_disabled
                ),
            );
            write_file(STATE_FILE, "Horny");
            current_package = active_package.clone();
            universal::zone_policy(&use_policy);
            write_file(HAL_STATE, format!("{}\n", use_hal));
            write_file(AGGHAL_STATE, format!("{}\n", use_agghal));
            if use_hal == "1" {
                aggressive::run(&caps, &use_policy, &use_zone);
                set_tag("service");
                notify("Thermal", &format!("🚀 Aggressive mode Apply for {}", active_package));
                log("SUCCESS", &format!("Aggressive mode applied for {}", active_package));
            } else {
                amature::run(&caps, &use_policy, &use_zone);
                set_tag("service");
                notify("Thermal", &format!("🤡 Amature mode Apply for {}", active_package));
                log("SUCCESS", &format!("Amature mode applied for {}", active_package));
            }
            thermal_disabled = true;
            log("INFO", "sleep 3");
            sleep(3);
        }

        if !target_horny && thermal_disabled {
            log("INFO", "transition: applying normal mode");
            write_file(STATE_FILE, "NotHorny");
            current_package.clear();
            balance::run(&caps);
            set_tag("service");
            notify("Thermal", "😴 Normal mode Apply");
            log("SUCCESS", "Normal mode applied");
            thermal_disabled = false;
            let _ = fs::remove_file(HAL_STATE);
            log("INFO", "sleep 3");
            sleep(3);
        }

        update_description();
        log("INFO", "sleep 7");
        sleep(7);
    }
}

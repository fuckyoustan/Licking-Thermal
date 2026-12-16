use std::fs;
use std::path::{Path, PathBuf};

use crate::chip::Caps;
use crate::util::*;

/// Permission flavour of the original `Miyabi` helper.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Aggressive,
    Amature,
    Balance,
}

impl Mode {
    pub fn put<P: AsRef<Path>>(self, p: P, val: &str) {
        match self {
            Mode::Balance => put444(p, val),
            Mode::Aggressive | Mode::Amature => put644(p, val),
        }
    }
}

pub const TZ_COOLER_NONE: &str = "0 0 no-cooler 0 0 no-cooler 0 0 no-cooler 0 0 no-cooler 0 0 no-cooler 0 0 no-cooler 0 0 no-cooler 0 0 no-cooler 0 0 no-cooler";
pub const TZ_COOLER_CPU_HEAVY: &str = "0 0 cpu_heavy 0 0 cpu_heavy 0 0 cpu_heavy 0 0 cpu_heavy 0 0 cpu_heavy 0 0 cpu_heavy 0 0 cpu_heavy 0 0 cpu_heavy 0 0 cpu_heavy";

pub fn power_supply_dirs() -> Vec<PathBuf> {
    sorted_entries("/sys/class/power_supply")
        .into_iter()
        .filter(|p| p.is_dir())
        .collect()
}

/// Siskaeee (aggressive/amature) and LanaRhoades (balance).
pub fn siskaeee(mode: Mode, caps: &Caps, disable_thermal: bool) {
    let on = if disable_thermal { "0" } else { "1" };

    if caps.mtk() {
        mode.put("/proc/eem/eem_status", on);
    }
    mode.put("/proc/sys/kernel/sched_boost", on);
    if caps.samsung() {
        mode.put("/sys/kernel/eara_thermal/enable", on);
    }
    mode.put("/sys/module/thermal/parameters/enabled", on);
    if caps.qcom() {
        mode.put("/sys/module/qpnp_bsi/parameters/bcl_enabled", on);
    }
    if caps.mtk() {
        mode.put(
            "/proc/mtk_batoc_throttling/battery_oc_protect_stop",
            if disable_thermal { "1" } else { "0" },
        );
    }

    if disable_thermal {
        run("cmd", &["thermalservice", "override-status", "0"]);
    } else {
        run("cmd", &["thermalservice", "reset"]);
    }
}

/// Honoka (aggressive/amature) and AsamiSugiura (balance): workqueue parameters.
pub fn workqueue(mode: Mode, disable_thermal: bool) {
    let val = if disable_thermal { "N" } else { "Y" };
    mode.put("/sys/module/workqueue/parameters/power_efficient", val);
    mode.put("/sys/module/workqueue/parameters/disable_numa", val);
}

fn has_package(pkg: &str) -> bool {
    run_out("pm", &["list", "packages"]).contains(pkg)
}

/// GinaGerson: remove joyose while thermal is disabled.
pub fn joyose_remove() {
    if has_package("com.xiaomi.joyose") {
        run(
            "cmd",
            &[
                "package",
                "uninstall",
                "-k",
                "--user",
                "0",
                "com.xiaomi.joyose",
            ],
        );
    }
}

/// GinaGerson (balance): restore joyose when thermal is re-enabled.
pub fn joyose_restore() {
    if !has_package("com.xiaomi.joyose") {
        run(
            "cmd",
            &["package", "install-existing", "com.xiaomi.joyose"],
        );
    }
}

/// AngelaWhite (aggressive/amature) and TeraPatrick (balance).
pub fn cpufreq(mode: Mode, caps: &Caps, values: [&str; 4]) {
    if !caps.mtk() {
        return;
    }
    let base = "/proc/cpufreq";
    mode.put(
        format!("{}/cpufreq_imax_thermal_protect", base),
        values[0],
    );
    mode.put(format!("{}/cpufreq_sched_disable", base), values[1]);
    mode.put(format!("{}/cpufreq_imax_enable", base), values[2]);
    mode.put(format!("{}/cpufreq_power_mode", base), values[3]);
}

/// SashaGrey (aggressive/amature) and NikkiBenz (balance).
pub fn gpufreq_power_limited(mode: Mode, caps: &Caps, disable_thermal: bool) {
    if !caps.mtk() {
        return;
    }
    let flag = if disable_thermal { "1" } else { "0" };
    for key in [
        "ignore_batt_oc",
        "ignore_batt_percent",
        "ignore_low_batt",
        "ignore_thermal_protect",
        "ignore_pbm_limited",
    ] {
        mode.put(
            "/proc/gpufreq/gpufreq_power_limited",
            &format!("{} {}", key, flag),
        );
    }
}

fn kgsl_dir() -> Option<PathBuf> {
    let direct = Path::new("/sys/class/kgsl/kgsl-3d0");
    if direct.is_dir() {
        return Some(direct.to_path_buf());
    }
    if is_dir("/sys/devices/platform/soc") {
        return find_nested_dir("/sys/devices/platform/soc", "kgsl", "kgsl-3d0");
    }
    None
}

/// AsamiSugiura (aggressive/amature) and Honoka (balance): kgsl sysfs knobs.
pub fn kgsl(mode: Mode, caps: &Caps, disable_thermal: bool) {
    if !caps.qcom() {
        return;
    }
    let Some(dir) = kgsl_dir() else {
        return;
    };
    let values: [&str; 9] = if disable_thermal {
        ["0", "0", "0", "0", "0", "1", "1", "1", "1"]
    } else {
        ["1", "1", "1", "1", "1", "0", "0", "0", "0"]
    };
    let names = [
        "throttling",
        "bus_split",
        "max_gpuclk",
        "adreno_idler_active",
        "thermal_pwrlevel",
        "force_no_nap",
        "force_rail_on",
        "force_bus_on",
        "force_clk_on",
    ];
    for (name, value) in names.iter().zip(values.iter()) {
        mode.put(dir.join(name), value);
    }
}

/// ValentinaNappi (aggressive/amature) and mysaaat (balance).
pub fn ppm(mode: Mode, caps: &Caps, disable_thermal: bool) {
    if !caps.mtk() {
        return;
    }
    mode.put(
        "/proc/ppm/enabled",
        if disable_thermal { "0" } else { "1" },
    );
    let flag = if disable_thermal { "0" } else { "1" };
    for idx in [2, 3, 4, 6, 7] {
        mode.put("/proc/ppm/policy_status", &format!("{} {}", idx, flag));
    }
}

/// MariaOzawa (aggressive/amature) and SaoriHara (balance).
pub fn power_supply(mode: Mode, caps: &Caps, disable_thermal: bool) {
    let val = if disable_thermal { "0" } else { "1" };
    for dir in power_supply_dirs() {
        mode.put(dir.join("thermal_limit"), val);
        if caps.qcom() {
            mode.put(dir.join("device").join("bcl_enabled"), val);
        }
    }
}

/// EmmaStone: MediaTek thermal zone configuration.
pub fn mtk_thermal_zones(mode: Mode, caps: &Caps, t_limit: &str, cooler: &str) {
    if !caps.mtk() {
        return;
    }
    if !is_file("/proc/driver/thermal/tzcpu") {
        return;
    }
    let nodes: [(&str, &str, &str); 9] = [
        ("tzcpu", "mtktscpu-sysrst", "200"),
        ("tzpmic", "mtktspmic-sysrst", "1000"),
        ("tzbattery", "mtktsbattery-sysrst", "1000"),
        ("tzpa", "mtk-cl-kshutdown00", "2000"),
        ("tzcharger", "mtktscharger-sysrst", "2000"),
        ("tzwmt", "mtktswmt-sysrst", "1000"),
        ("tzbts", "mtktsAP-sysrst", "1000"),
        ("tzbtsnrpa", "mtk-cl-kshutdown01", "1000"),
        ("tzbtspa", "mtk-cl-kshutdown02", "1000"),
    ];
    for (file, sensor, delay) in nodes {
        let value = format!("1 {}000 0 {} {} {}", t_limit, sensor, cooler, delay);
        mode.put(format!("/proc/driver/thermal/{}", file), &value);
    }
}

/// Barbamiska (aggressive/amature) and AbellaDanger (balance).
pub fn msm_thermal(mode: Mode, caps: &Caps, disable_thermal: bool) {
    if !caps.qcom() {
        return;
    }
    let predicate = |p: &Path| {
        p.file_name().map(|n| n == "enabled").unwrap_or(false)
            && p.to_string_lossy().contains("msm_thermal")
    };
    let mut files = Vec::new();
    collect_files("/sys", &predicate, &mut files);

    for file in files {
        let current = read_trim(&file);
        let target = if disable_thermal {
            match current.as_str() {
                "Y" => Some("N"),
                "1" => Some("0"),
                _ => None,
            }
        } else {
            match current.as_str() {
                "N" => Some("Y"),
                "0" => Some("1"),
                _ => None,
            }
        };
        if let Some(value) = target {
            mode.put(&file, value);
        }
    }
}

/// EvaElfie (aggressive/amature, chmod 000) and AngelaWhite (balance, chmod 644).
pub fn mali(mode: Mode, caps: &Caps, disable_thermal: bool) {
    let _ = mode;
    if !caps.mali {
        return;
    }
    let perm = if disable_thermal { 0o000 } else { 0o644 };
    let mut dirs: Vec<PathBuf> = fs::read_dir("/sys/devices")
        .map(|rd| {
            rd.flatten()
                .filter(|e| {
                    e.file_name().to_string_lossy().ends_with(".mali") && e.path().is_dir()
                })
                .map(|e| e.path())
                .collect()
        })
        .unwrap_or_default();
    dirs.sort();

    for dir in dirs {
        set_mode(dir.join("tmu"), perm);
        if let Ok(rd) = fs::read_dir(&dir) {
            for entry in rd.flatten() {
                if entry.file_name().to_string_lossy().starts_with("throttling") {
                    set_mode(entry.path(), perm);
                }
            }
        }
        set_mode(dir.join("tripping"), perm);
    }
}

/// Disabled in the original scripts, kept for reference.
#[allow(dead_code)]
pub fn sora_aoi() {
    let props = run_out("getprop", &[]);
    for line in props.lines() {
        let Some((key, _)) = line.split_once(':') else {
            continue;
        };
        let key = key.trim().trim_start_matches('[').trim_end_matches(']');
        if key.to_ascii_lowercase().contains("thermal") {
            let values = ["YESDADDY", "FUCK", "AHHH", "LICKIT"];
            let value = values[(std::process::id() as usize) % values.len()];
            run("resetprop", &[key, value]);
            run("setprop", &[key, value]);
        }
    }
}

/// Disabled in the original anal.sh, kept for reference.
#[allow(dead_code)]
pub fn mikami_yua() {
    let props = run_out("getprop", &[]);
    for line in props.lines() {
        let Some((key, _)) = line.split_once(':') else {
            continue;
        };
        let key = key.trim().trim_start_matches('[').trim_end_matches(']');
        let lower = key.to_ascii_lowercase();
        if lower.contains("thermal") || lower.contains("temp") || lower.contains("throttl") {
            run("setprop", &[key, "running"]);
        }
    }
}

#[cfg(test)]
mod node_tests {
    use super::*;
    #[test]
    fn reversible_targets_only() {
        assert!(!known_node("/proc/ppm/policy_status"));
        assert!(!known_node("/sys/devices/other/enable"));
        assert!(!scalar("current: 42"));
        assert!(scalar("37"));
        let path = "/proc/cpufreq/cpufreq_imax_enable";
        assert_eq!(target(path, "0", true, ""), Some("2"));
        assert_eq!(target(path, "0", false, ""), Some("1"));
        assert_eq!(
            target("/sys/module/thermal/parameters/enabled", "Y", true, ""),
            Some("N")
        );
    }
}

use std::fs;
use std::path::{Path, PathBuf};

use crate::chip::Caps;
use crate::recovery::{Entry, Op};
use crate::util::*;

const BASE: &[&str] = &[
    "/proc/sys/kernel/sched_boost",
    "/sys/module/thermal/parameters/enabled",
    "/sys/module/workqueue/parameters/power_efficient",
    "/sys/module/workqueue/parameters/disable_numa",
];
const MTK: &[&str] = &[
    "/proc/eem/eem_status",
    "/proc/mtk_batoc_throttling/battery_oc_protect_stop",
    "/proc/ppm/enabled",
    "/proc/cpufreq/cpufreq_imax_thermal_protect",
    "/proc/cpufreq/cpufreq_sched_disable",
    "/proc/cpufreq/cpufreq_imax_enable",
    "/proc/cpufreq/cpufreq_power_mode",
];
const QCOM: &[&str] = &[
    "/sys/module/qpnp_bsi/parameters/bcl_enabled",
    "/sys/module/msm_thermal/parameters/enabled",
];
const SAMSUNG: &str = "/sys/kernel/eara_thermal/enable";
const KGSL: &[&str] = &[
    "throttling",
    "bus_split",
    "adreno_idler_active",
    "thermal_pwrlevel",
    "force_no_nap",
    "force_rail_on",
    "force_bus_on",
    "force_clk_on",
];
const THERMAL: &str = "/sys/devices/virtual/thermal/";
const CPU: &str = "/sys/devices/system/cpu/";
pub fn known_node(p: &str) -> bool {
    let name = p.rsplit('/').next().unwrap_or_default();
    BASE.contains(&p)
        || MTK.contains(&p)
        || QCOM.contains(&p)
        || p == SAMSUNG
        || (p.starts_with(THERMAL) && matches!(name, "policy" | "mode" | "thm_enable"))
        || (p.starts_with(CPU)
            && name == "online"
            && p.strip_prefix(CPU).is_some_and(|s| s.starts_with("cpu")))
        || (p.starts_with("/sys/devices/") && p.contains("/kgsl-3d0/") && KGSL.contains(&name))
}
fn scalar(s: &str) -> bool {
    matches!(s, "Y" | "N" | "enabled" | "disabled") || s.parse::<i64>().is_ok()
}
fn policy_name(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c))
}
fn target<'a>(p: &str, current: &str, aggressive: bool, policy: &'a str) -> Option<&'a str> {
    if !known_node(p) {
        return None;
    }
    let name = p.rsplit('/').next()?;
    if name == "policy" {
        return (policy_name(policy) && policy_name(current)).then_some(policy);
    }
    if !scalar(current) {
        return None;
    }
    Some(match name {
        "cpufreq_imax_enable" => {
            if aggressive {
                "2"
            } else {
                "1"
            }
        }
        "cpufreq_power_mode" => {
            if aggressive {
                "3"
            } else {
                "0"
            }
        }
        "mode" => "disabled",
        "online"
        | "force_no_nap"
        | "force_rail_on"
        | "force_bus_on"
        | "force_clk_on"
        | "cpufreq_sched_disable"
        | "battery_oc_protect_stop" => "1",
        _ if matches!(current, "Y" | "N") => "N",
        _ => "0",
    })
}

pub fn discover(caps: &Caps) -> Vec<Entry> {
    let mut files: Vec<PathBuf> = BASE.iter().map(PathBuf::from).collect();
    if caps.mtk() {
        files.extend(MTK.iter().map(PathBuf::from));
    }
    if caps.samsung() {
        files.push(SAMSUNG.into());
    }
    if caps.qcom() {
        files.extend(QCOM.iter().map(PathBuf::from));
        let dir = Path::new("/sys/class/kgsl/kgsl-3d0");
        files.extend(KGSL.iter().map(|n| dir.join(n)));
    }
    if caps.mali {
        let mut dirs = Vec::new();
        collect_dirs(
            "/sys/devices",
            &|p| p.to_string_lossy().ends_with(".mali"),
            &mut dirs,
        );
        for dir in dirs {
            if let Some(d) = dir.to_str() {
                files.extend(sorted_entries(d).into_iter().filter(|p| {
                    p.file_name().and_then(|s| s.to_str()).is_some_and(|n| {
                        matches!(n, "tmu" | "tripping") || n.starts_with("throttling")
                    })
                }));
            }
        }
    }
    files.extend(sorted_entries(CPU).into_iter().map(|p| p.join("online")));
    collect_files(THERMAL, &|_| true, &mut files);
    let mut seen = std::collections::HashSet::new();
    let mut entries = Vec::new();
    for file in files {
        let Ok(path) = fs::canonicalize(file) else {
            continue;
        };
        let Some(p) = path.to_str() else { continue };
        if !seen.insert(p.to_string()) || p.contains(' ') {
            continue;
        }
        let Some(mode) = node_mode(p) else { continue };
        if known_node(p) {
            let original = read_trim(p);
            if target(p, &original, false, "step_wise").is_some() {
                entries.push(Entry::new(Op::Node, p, &original, mode, ""));
                continue;
            }
        }
        if p.starts_with(THERMAL) || p.contains(".mali/") {
            entries.push(Entry::new(Op::Mode, p, "", mode, ""));
        }
    }
    entries
}

pub fn plan_nodes(baseline: &[Entry], aggressive: bool, kill: bool, policy: &str) -> Vec<Entry> {
    let mut entries = Vec::new();
    for base in baseline {
        let p = &base.path;
        let zone = p.starts_with(THERMAL);
        let mut e = base.clone();
        if base.op == Op::Node && (!zone || !kill || p.ends_with("/policy")) {
            if p.starts_with(CPU) {
                e.value = read_trim(p);
                if e.value!="0" {continue;}
                let Some(mode)=node_mode(p) else {continue};
                e.mode=mode;
            }
            if let Some(v) = target(p, &e.value, aggressive, policy) {
                e.applied = v.into();
                if kill && zone {
                    e.guard = "kill".into();
                }
                entries.push(e);
                continue;
            }
        }
        if (zone && kill) || (base.op == Op::Mode && !zone) {
            e.op = Op::Mode;
            entries.push(e);
        }
    }
    entries
}

/// Logs an operation's start (INFO) and end (SUCCESS) with a summary message.
/// Preserves all existing log calls inside the function body.
macro_rules! log_operation {
    ($func:expr, $start_msg:expr, $body:block) => {{
        log("INFO", &format!("{}: {}", $func, $start_msg));
        let result = $body;
        log("SUCCESS", &format!("{}: done", $func));
        result
    }};
    ($func:expr, $start_msg:expr, $end_msg:expr, $body:block) => {{
        log("INFO", &format!("{}: {}", $func, $start_msg));
        let result = $body;
        log("SUCCESS", &format!("{}: {}", $func, $end_msg));
        result
    }};
}

pub(crate) use log_operation;

/// Permission flavour of the original `Miyabi` helper.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Aggressive,
    Amature,
    Balance,
}

impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Mode::Aggressive => "aggressive",
            Mode::Amature => "amature",
            Mode::Balance => "balance",
        }
    }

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

fn skip_vendor(func: &str, required: &str, caps: &Caps) {
    log(
        "INFO",
        &format!(
            "{}: skipped (requires {} chip, detected {:?})",
            func, required, caps.soc
        ),
    );
}

/// Siskaeee (aggressive/amature) and LanaRhoades (balance).
pub fn siskaeee(mode: Mode, caps: &Caps, disable_thermal: bool) {
    let on = if disable_thermal { "0" } else { "1" };
    log_operation!(
        "siskaeee",
        &format!(
            "{} thermal (mode={}, soc={:?})",
            if disable_thermal {
                "disable"
            } else {
                "restore"
            },
            mode.label(),
            caps.soc
        ),
        &format!("done (mode={})", mode.label()),
        {
            if caps.mtk() {
                mode.put("/proc/eem/eem_status", on);
            } else {
                skip_vendor("/proc/eem/eem_status", "MediaTek", caps);
            }
            mode.put("/proc/sys/kernel/sched_boost", on);
            if caps.samsung() {
                mode.put("/sys/kernel/eara_thermal/enable", on);
            } else {
                skip_vendor("/sys/kernel/eara_thermal/enable", "Samsung", caps);
            }
            mode.put("/sys/module/thermal/parameters/enabled", on);
            if caps.qcom() {
                mode.put("/sys/module/qpnp_bsi/parameters/bcl_enabled", on);
            } else {
                skip_vendor(
                    "/sys/module/qpnp_bsi/parameters/bcl_enabled",
                    "Qualcomm",
                    caps,
                );
            }
            if caps.mtk() {
                mode.put(
                    "/proc/mtk_batoc_throttling/battery_oc_protect_stop",
                    if disable_thermal { "1" } else { "0" },
                );
            } else {
                skip_vendor("/proc/mtk_batoc_throttling", "MediaTek", caps);
            }

            if disable_thermal {
                run("cmd", &["thermalservice", "override-status", "0"]);
            } else {
                run("cmd", &["thermalservice", "reset"]);
            }
        }
    );
}

/// Honoka (aggressive/amature) and AsamiSugiura (balance): workqueue parameters.
pub fn workqueue(mode: Mode, disable_thermal: bool) {
    let val = if disable_thermal { "N" } else { "Y" };
    log_operation!(
        "workqueue",
        &format!("setting parameters to '{}' (mode={})", val, mode.label()),
        {
            mode.put("/sys/module/workqueue/parameters/power_efficient", val);
            mode.put("/sys/module/workqueue/parameters/disable_numa", val);
        }
    );
}

fn has_package(pkg: &str) -> bool {
    run_out("pm", &["list", "packages"]).contains(pkg)
}

/// GinaGerson: remove joyose while thermal is disabled.
pub fn joyose_remove() {
    let installed = has_package("com.xiaomi.joyose");
    log_operation!(
        "joyose",
        if installed {
            "com.xiaomi.joyose found, uninstalling"
        } else {
            "com.xiaomi.joyose not installed, skip"
        },
        {
            if installed {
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
    );
}

/// GinaGerson (balance): restore joyose when thermal is re-enabled.
pub fn joyose_restore() {
    let installed = has_package("com.xiaomi.joyose");
    log_operation!(
        "joyose",
        if !installed {
            "com.xiaomi.joyose missing, installing existing"
        } else {
            "com.xiaomi.joyose already installed, skip"
        },
        {
            if !installed {
                run("cmd", &["package", "install-existing", "com.xiaomi.joyose"]);
            }
        }
    );
}

/// AngelaWhite (aggressive/amature) and TeraPatrick (balance).
pub fn cpufreq(mode: Mode, caps: &Caps, values: [&str; 4]) {
    if !caps.mtk() {
        skip_vendor("cpufreq", "MediaTek", caps);
        return;
    }
    log(
        "INFO",
        &format!("cpufreq: applying {:?} (mode={})", values, mode.label()),
    );
    let base = "/proc/cpufreq";
    mode.put(format!("{}/cpufreq_imax_thermal_protect", base), values[0]);
    mode.put(format!("{}/cpufreq_sched_disable", base), values[1]);
    mode.put(format!("{}/cpufreq_imax_enable", base), values[2]);
    mode.put(format!("{}/cpufreq_power_mode", base), values[3]);
    log("SUCCESS", "cpufreq: done");
}

/// SashaGrey (aggressive/amature) and NikkiBenz (balance).
pub fn gpufreq_power_limited(mode: Mode, caps: &Caps, disable_thermal: bool) {
    if !caps.mtk() {
        skip_vendor("gpufreq_power_limited", "MediaTek", caps);
        return;
    }
    let flag = if disable_thermal { "1" } else { "0" };
    log(
        "INFO",
        &format!(
            "gpufreq_power_limited: writing 5 ignore keys with flag '{}' (mode={})",
            flag,
            mode.label()
        ),
    );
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
    log("SUCCESS", "gpufreq_power_limited: done");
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
        skip_vendor("kgsl", "Qualcomm", caps);
        return;
    }
    let Some(dir) = kgsl_dir() else {
        log("WARNING", "kgsl: kgsl-3d0 directory not found, skip");
        return;
    };
    log(
        "INFO",
        &format!(
            "kgsl: using {}, {} thermal (mode={})",
            dir.display(),
            if disable_thermal {
                "disable"
            } else {
                "restore"
            },
            mode.label()
        ),
    );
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
    log("SUCCESS", "kgsl: done");
}

/// ValentinaNappi (aggressive/amature) and mysaaat (balance).
pub fn ppm(mode: Mode, caps: &Caps, disable_thermal: bool) {
    if !caps.mtk() {
        skip_vendor("ppm", "MediaTek", caps);
        return;
    }
    log(
        "INFO",
        &format!(
            "ppm: {} thermal (mode={})",
            if disable_thermal {
                "disable"
            } else {
                "restore"
            },
            mode.label()
        ),
    );
    mode.put("/proc/ppm/enabled", if disable_thermal { "0" } else { "1" });
    let flag = if disable_thermal { "0" } else { "1" };
    for idx in [2, 3, 4, 6, 7] {
        mode.put("/proc/ppm/policy_status", &format!("{} {}", idx, flag));
    }
    log("SUCCESS", "ppm: done");
}

/// MariaOzawa (aggressive/amature) and SaoriHara (balance).
pub fn power_supply(mode: Mode, caps: &Caps, disable_thermal: bool) {
    let val = if disable_thermal { "0" } else { "1" };
    let dirs = power_supply_dirs();
    log_operation!(
        "power_supply",
        &format!(
            "{} devices, thermal_limit='{}', bcl_enabled={} (mode={})",
            dirs.len(),
            val,
            if caps.qcom() {
                "Qualcomm-gated"
            } else {
                "skipped, requires Qualcomm"
            },
            mode.label()
        ),
        {
            for dir in dirs {
                mode.put(dir.join("thermal_limit"), val);
                if caps.qcom() {
                    mode.put(dir.join("device").join("bcl_enabled"), val);
                }
            }
        }
    );
}

/// EmmaStone: MediaTek thermal zone configuration.
pub fn mtk_thermal_zones(mode: Mode, caps: &Caps, t_limit: &str, cooler: &str) {
    if !caps.mtk() {
        skip_vendor("mtk_thermal_zones", "MediaTek", caps);
        return;
    }
    if !is_file("/proc/driver/thermal/tzcpu") {
        log(
            "WARNING",
            "mtk_thermal_zones: /proc/driver/thermal/tzcpu not found, skip",
        );
        return;
    }
    log(
        "INFO",
        &format!(
            "mtk_thermal_zones: t_limit={}, cooler='{}' (mode={})",
            t_limit,
            cooler,
            mode.label()
        ),
    );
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
    log("SUCCESS", "mtk_thermal_zones: done");
}

/// Barbamiska (aggressive/amature) and AbellaDanger (balance).
pub fn msm_thermal(mode: Mode, caps: &Caps, disable_thermal: bool) {
    if !caps.qcom() {
        skip_vendor("msm_thermal", "Qualcomm", caps);
        return;
    }
    log(
        "INFO",
        &format!(
            "msm_thermal: scanning /sys for *msm_thermal*/enabled (mode={}, {})",
            mode.label(),
            if disable_thermal {
                "disable"
            } else {
                "restore"
            }
        ),
    );
    let predicate = |p: &Path| {
        p.file_name().map(|n| n == "enabled").unwrap_or(false)
            && p.to_string_lossy().contains("msm_thermal")
    };
    let mut files = Vec::new();
    collect_files("/sys", &predicate, &mut files);
    log(
        "INFO",
        &format!("msm_thermal: found {} matching file(s)", files.len()),
    );

    let mut unchanged = 0usize;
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
        match target {
            Some(value) => mode.put(&file, value),
            None => unchanged += 1,
        }
    }
    log(
        "INFO",
        &format!("msm_thermal: done ({} unchanged)", unchanged),
    );
}

/// EvaElfie (aggressive/amature, chmod 000) and AngelaWhite (balance, chmod 644).
pub fn mali(mode: Mode, caps: &Caps, disable_thermal: bool) {
    let _ = mode;
    if !caps.mali {
        log(
            "INFO",
            &format!("mali: skipped (no Mali GPU detected, soc={:?})", caps.soc),
        );
        return;
    }
    let perm = if disable_thermal { 0o000 } else { 0o644 };
    let mut dirs = Vec::new();
    collect_dirs(
        "/sys/devices",
        &|path: &Path| {
            path.file_name()
                .map(|name| name.to_string_lossy().ends_with(".mali"))
                .unwrap_or(false)
        },
        &mut dirs,
    );
    dirs.sort();
    log(
        "INFO",
        &format!(
            "mali: chmod {:o} tmu/throttling*/tripping on {} dir(s) (mode={})",
            perm,
            dirs.len(),
            mode.label()
        ),
    );
    if dirs.is_empty() {
        log("WARNING", "mali: no /sys/devices/*.mali directory found");
    }

    for dir in dirs {
        let tmu = dir.join("tmu");
        if tmu.is_file() {
            set_mode(tmu, perm);
        }
        if let Ok(rd) = fs::read_dir(&dir) {
            for entry in rd.flatten() {
                if entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("throttling")
                    && entry.path().is_file()
                {
                    set_mode(entry.path(), perm);
                }
            }
        }
        let tripping = dir.join("tripping");
        if tripping.is_file() {
            set_mode(tripping, perm);
        }
    }
    log("SUCCESS", "mali: done");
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

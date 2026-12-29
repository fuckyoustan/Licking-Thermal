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
    "max_gpuclk",
    "adreno_idler_active",
    "thermal_pwrlevel",
    "force_no_nap",
    "force_rail_on",
    "force_bus_on",
    "force_clk_on",
];
const THERMAL: &str = "/sys/devices/virtual/thermal/";
const CPU: &str = "/sys/devices/system/cpu/";
pub const QUEUE: &[&str] = &["iostats", "rotational", "add_random", "iosched/slice_idle"];
pub fn queue_node(p: &str) -> bool {
    p.starts_with("/sys/devices/")
        && p.rsplit_once("/queue/")
            .is_some_and(|(_, name)| QUEUE.contains(&name))
}
pub fn policy_node(p: &str) -> bool {
    p.starts_with(THERMAL) && p.ends_with("/policy")
}
pub fn known_node(p: &str) -> bool {
    let name = p.rsplit('/').next().unwrap_or_default();
    BASE.contains(&p)
        || queue_node(p)
        || MTK.contains(&p)
        || QCOM.contains(&p)
        || p == SAMSUNG
        || (p.starts_with("/sys/devices/")
            && (name == "bcl_enabled" || (name == "thermal_limit" && p.contains("/power_supply/"))))
        || (p.starts_with("/sys/") && p.contains("msm_thermal") && name == "enabled")
        || (p.starts_with(THERMAL) && matches!(name, "policy" | "mode" | "thm_enable"))
        || (p.starts_with(CPU)
            && name == "online"
            && p.strip_prefix(CPU).is_some_and(|s| s.starts_with("cpu")))
        || (p.starts_with("/sys/devices/") && p.contains("/kgsl-3d0/") && KGSL.contains(&name))
}
fn scalar(s: &str) -> bool {
    matches!(s, "Y" | "N" | "enabled" | "disabled") || s.parse::<i64>().is_ok()
}
pub fn policy_name(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c))
}
fn target<'a>(p: &str, current: &str, aggressive: bool, policy: &'a str) -> Option<&'a str> {
    if !known_node(p) {
        return None;
    }
    let name = p.rsplit('/').next()?;
    if p.contains("msm_thermal") && name == "enabled" {
        return match current {
            "Y" => Some("N"),
            "1" => Some("0"),
            _ => None,
        };
    }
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
    for dev in sorted_entries("/sys/block") {
        files.extend(QUEUE.iter().map(|name| dev.join("queue").join(name)));
    }
    if caps.mtk() {
        files.extend(crate::mtk::files());
        files.extend(MTK.iter().map(PathBuf::from));
    }
    if caps.samsung() {
        files.push(SAMSUNG.into());
    }
    if caps.qcom() {
        files.extend(QCOM.iter().map(PathBuf::from));
        let dir = Path::new("/sys/class/kgsl/kgsl-3d0");
        files.extend(KGSL.iter().map(|n| dir.join(n)));
        if !dir.is_dir() {
            let mut dirs = vec![];
            collect_dirs(
                "/sys/devices/platform/soc",
                &|p| p.ends_with("kgsl/kgsl-3d0"),
                &mut dirs,
            );
            for d in dirs {
                files.extend(KGSL.iter().map(|n| d.join(n)));
            }
        }
        collect_files(
            "/sys",
            &|p| p.ends_with("enabled") && p.to_string_lossy().contains("msm_thermal"),
            &mut files,
        );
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
        if crate::mtk::known(p) {
            if let Ok(raw) = fs::read_to_string(p) {
                entries.push(Entry::new(
                    Op::Report,
                    p,
                    &crate::mtk::encode(&raw),
                    mode,
                    "",
                ));
            }
            continue;
        }
        if known_node(p) {
            let original = read_trim(p);
            if target(p, &original, false, "step_wise").is_some()
                || (p.contains("msm_thermal") && matches!(original.as_str(), "N" | "0"))
            {
                entries.push(Entry::new(Op::Node, p, &original, mode, ""));
                continue;
            }
        }
        if p.starts_with(THERMAL) || p.contains(".mali/") {
            entries.push(Entry::new(Op::Mode, p, "", mode, ""));
        }
    }
    entries.extend(
        crate::charge::profile_nodes(caps.qcom())
            .into_iter()
            .filter(|e| seen.insert(e.path.clone())),
    );
    entries
}

fn snapshot(e: &mut Entry, mode: u32, value: String, id: &str) -> bool {
    if e.op == Op::Node {
        let Some(next) = target(&e.path, &value, false, "step_wise") else {
            return false;
        };
        if e.path.contains("msm_thermal") {
            e.applied = next.into();
        }
        e.value = value;
    }
    e.mode = mode;
    e.guard = format!("{}|{id}", if e.guard == "kill" { "kill" } else { "node" });
    true
}

pub fn plan_nodes(baseline: &[Entry], aggressive: bool, kill: bool, policy: &str) -> Vec<Entry> {
    plan_selected(
        baseline.iter().filter(|e| !queue_node(&e.path)),
        aggressive,
        kill,
        policy,
    )
}
pub fn plan_global(baseline: &[Entry], policy: Option<&str>) -> Vec<Entry> {
    let selected = baseline.iter().filter(|e| {
        e.op == Op::Node
            && if policy.is_some() {
                policy_node(&e.path)
            } else {
                queue_node(&e.path)
            }
    });
    plan_selected(selected, false, false, policy.unwrap_or_default())
}
fn plan_selected<'a>(
    baseline: impl Iterator<Item = &'a Entry>,
    aggressive: bool,
    kill: bool,
    policy: &str,
) -> Vec<Entry> {
    let Ok(table) = fs::read_to_string("/proc/self/mountinfo") else {
        return Vec::new();
    };
    let mounted: std::collections::HashSet<_> = table
        .lines()
        .filter_map(|l| l.split_ascii_whitespace().nth(4))
        .collect();
    let mut entries = Vec::new();
    for base in baseline {
        let p = &base.path;
        let zone = p.starts_with(THERMAL);
        let mut e = base.clone();
        if e.op == Op::Report {
            if mounted.contains(p.as_str()) {
                continue;
            }
            if let (Ok(raw), Some(mode), Ok(id)) = (
                fs::read_to_string(p),
                node_mode(p),
                crate::universal::identity(Path::new(p)),
            ) {
                let mut group = crate::mtk::commands(p, &raw, aggressive);
                if group.is_empty() {
                    warn_once(p, "unknown driver report");
                }
                for e in &mut group {
                    e.mode = mode;
                    e.guard = format!("{}|{id}", crate::mtk::encode(&raw));
                }
                entries.extend(group);
            }
            continue;
        }
        if base.op == Op::Node && (!zone || !kill || p.ends_with("/policy")) {
            let planned = if p.contains("msm_thermal") && p.ends_with("/enabled") {
                Some("")
            } else {
                target(p, &e.value, aggressive, policy)
            };
            if let Some(v) = planned {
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
    entries.retain_mut(|e| {
        let p = Path::new(&e.path);
        if p.ancestors()
            .take_while(|a| *a != Path::new("/sys") && *a != Path::new("/proc"))
            .any(|a| mounted.contains(a.to_str().unwrap_or_default()))
        {
            return false;
        }
        let Ok(id) = crate::universal::identity(p) else {
            return false;
        };
        let Some(mode) = node_mode(&e.path) else {
            return false;
        };
        let value = if e.op == Op::Node {
            read_trim(&e.path)
        } else {
            String::new()
        };
        if e.path.starts_with(CPU) && value != "0" {
            return false;
        }
        e.op == Op::Command || snapshot(e, mode, value, &id)
    });
    entries
}

#[cfg(test)]
mod node_tests {
    use super::*;
    #[test]
    fn msm_only_accepts_legacy_transitions() {
        let path = QCOM[1];
        for v in ["2", "enabled", "disabled", "N", "0"] {
            assert_eq!(target(path, v, true, ""), None);
        }
        let mut e = Entry::new(Op::Node, path, "Y", 0o644, "N");
        assert!(snapshot(&mut e, 0o644, "1".into(), "dev"));
        assert_eq!(e.applied, "0");
    }
    #[test]
    fn chip_paths() {
        assert_eq!(KGSL.len(), 9);
        assert_eq!(
            target(
                "/sys/devices/platform/soc/x/kgsl/kgsl-3d0/max_gpuclk",
                "500",
                true,
                ""
            ),
            Some("0")
        );
        assert_eq!(
            target(
                "/sys/devices/platform/msm_thermal/parameters/enabled",
                "Y",
                true,
                ""
            ),
            Some("N")
        );
    }
    #[test]
    fn session_snapshot_preserves_current_mode_and_value() {
        let mut e = crate::recovery::tests::sample();
        assert!(snapshot(&mut e, 0o640, "19".into(), "1:3"));
        assert_eq!(
            (e.mode, e.value.as_str(), e.guard.as_str()),
            (0o640, "19", "node|1:3")
        );
        assert!(!snapshot(&mut e, 0o640, "invalid value".into(), "1:3"));
    }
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

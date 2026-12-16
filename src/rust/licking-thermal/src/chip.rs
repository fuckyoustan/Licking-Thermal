use std::fs;

use crate::util::{exists, is_dir, run_out};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Soc {
    MediaTek,
    Qualcomm,
    Samsung,
    Tensor,
    Kirin,
    Unisoc,
    Other,
}

#[derive(Clone, Copy, Debug)]
pub struct Caps {
    pub soc: Soc,
    /// Mali GPU found at /sys/devices/*.mali (independent of the SoC group)
    pub mali: bool,
    /// MIUI / HyperOS ROM detected
    #[allow(dead_code)]
    pub miui: bool,
}

impl Caps {
    pub fn mtk(&self) -> bool {
        self.soc == Soc::MediaTek
    }

    pub fn qcom(&self) -> bool {
        self.soc == Soc::Qualcomm
    }

    pub fn samsung(&self) -> bool {
        self.soc == Soc::Samsung
    }
}

fn prop(key: &str) -> String {
    run_out("getprop", &[key]).trim().to_string()
}

fn cpuinfo_hardware() -> String {
    let txt = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    for line in txt.lines() {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("Hardware") {
                return v.trim().to_string();
            }
        }
    }
    String::new()
}

fn classify(raw: &str) -> Option<Soc> {
    let s = raw.trim().to_ascii_lowercase();
    if s.is_empty() {
        return None;
    }
    if s.contains("mediatek")
        || s.contains("mtk")
        || s.starts_with("mt")
        || s.contains("helio")
        || s.contains("dimensity")
    {
        return Some(Soc::MediaTek);
    }
    if s.contains("qualcomm")
        || s.contains("snapdragon")
        || ["msm", "sdm", "sm", "apq", "qcs", "qcom", "mdm"]
            .iter()
            .any(|p| s.starts_with(p))
    {
        return Some(Soc::Qualcomm);
    }
    if s.contains("exynos")
        || s.contains("samsung")
        || s.starts_with("s5e")
        || s.starts_with("universal")
    {
        return Some(Soc::Samsung);
    }
    if s.contains("google")
        || s.contains("tensor")
        || s.starts_with("gs1")
        || s.starts_with("gs2")
        || s.starts_with("gs3")
        || ["zuma", "ripcurrent", "caimito"].contains(&s.as_str())
    {
        return Some(Soc::Tensor);
    }
    if s.contains("kirin") || s.contains("hisilicon") || s.starts_with("hi3") {
        return Some(Soc::Kirin);
    }
    if s.contains("unisoc")
        || s.contains("spreadtrum")
        || s.starts_with("ums")
        || s.starts_with("sc9")
        || s.starts_with("t6")
    {
        return Some(Soc::Unisoc);
    }
    None
}

fn fallback_soc() -> Soc {
    if is_dir("/proc/ppm")
        || is_dir("/proc/driver/thermal")
        || exists("/proc/mtk_batoc_throttling")
        || is_dir("/proc/gpufreq")
    {
        Soc::MediaTek
    } else if is_dir("/sys/class/kgsl") {
        Soc::Qualcomm
    } else if exists("/sys/kernel/eara_thermal") {
        Soc::Samsung
    } else {
        Soc::Other
    }
}

fn has_mali() -> bool {
    fs::read_dir("/sys/devices")
        .map(|rd| {
            rd.flatten().any(|e| {
                e.file_name().to_string_lossy().ends_with(".mali") && e.path().is_dir()
            })
        })
        .unwrap_or(false)
}

pub fn detect() -> Caps {
    let candidates = [
        prop("ro.soc.manufacturer"),
        prop("ro.board.platform"),
        prop("ro.hardware"),
        cpuinfo_hardware(),
    ];

    let mut soc = Soc::Other;
    for candidate in candidates.iter() {
        if let Some(found) = classify(candidate) {
            soc = found;
            break;
        }
    }
    if soc == Soc::Other {
        soc = fallback_soc();
    }

    let miui = !prop("ro.miui.ui.version.name").is_empty()
        || !prop("ro.mi.os.version.name").is_empty()
        || !prop("ro.miui.ui.version.code").is_empty();

    Caps {
        soc,
        mali: has_mali(),
        miui,
    }
}

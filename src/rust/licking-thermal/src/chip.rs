use std::fs;
use std::path::Path;

use crate::util::{collect_dirs, exists, is_dir, log, run_out};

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

    pub fn describe(&self) -> String {
        format!(
            "soc={:?} (mtk={}, qcom={}, samsung={}, tensor={}, kirin={}, unisoc={}) mali={} miui={}",
            self.soc,
            self.mtk(),
            self.qcom(),
            self.samsung(),
            self.soc == Soc::Tensor,
            self.soc == Soc::Kirin,
            self.soc == Soc::Unisoc,
            self.mali,
            self.miui
        )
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
        log(
            "INFO",
            "chip detect: fallback path match -> MediaTek (/proc/ppm, /proc/driver/thermal, /proc/mtk_batoc_throttling or /proc/gpufreq)",
        );
        Soc::MediaTek
    } else if is_dir("/sys/class/kgsl") {
        log("INFO", "chip detect: fallback path match -> Qualcomm (/sys/class/kgsl)");
        Soc::Qualcomm
    } else if exists("/sys/kernel/eara_thermal") {
        log(
            "INFO",
            "chip detect: fallback path match -> Samsung (/sys/kernel/eara_thermal)",
        );
        Soc::Samsung
    } else {
        log("WARNING", "chip detect: no fallback path matched -> Other");
        Soc::Other
    }
}

fn has_mali() -> bool {
    let mut found: Vec<String> = Vec::new();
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
    for path in dirs {
        found.push(path.display().to_string());
    }
    found.sort();
    if found.is_empty() {
        log("INFO", "chip detect: mali=false (no nested /sys/devices/*.mali directory)");
        false
    } else {
        log(
            "INFO",
            &format!("chip detect: mali=true ({})", found.join(", ")),
        );
        true
    }
}

pub fn detect() -> Caps {
    let candidates: [(&str, String); 4] = [
        ("ro.soc.manufacturer", prop("ro.soc.manufacturer")),
        ("ro.board.platform", prop("ro.board.platform")),
        ("ro.hardware", prop("ro.hardware")),
        ("/proc/cpuinfo Hardware", cpuinfo_hardware()),
    ];

    let mut soc = Soc::Other;
    let mut source = "fallback";
    for (name, value) in candidates.iter() {
        if value.is_empty() {
            log("INFO", &format!("chip detect: {} is empty", name));
        } else {
            log("INFO", &format!("chip detect: {} = '{}'", name, value));
        }
        if soc == Soc::Other {
            if let Some(found) = classify(value) {
                soc = found;
                source = name;
                log(
                    "INFO",
                    &format!("chip detect: classified {:?} from {}", soc, name),
                );
            }
        }
    }
    if soc == Soc::Other {
        soc = fallback_soc();
    }

    let miui_props = [
        "ro.miui.ui.version.name",
        "ro.mi.os.version.name",
        "ro.miui.ui.version.code",
    ];
    let mut miui = false;
    for key in miui_props {
        let value = prop(key);
        if !value.is_empty() {
            miui = true;
            log("INFO", &format!("chip detect: miui=true ({} = '{}')", key, value));
            break;
        }
    }
    if !miui {
        log(
            "INFO",
            "chip detect: miui=false (no MIUI/HyperOS property found)",
        );
    }

    let mali = has_mali();

    let caps = Caps { soc, mali, miui };
    log(
        "SUCCESS",
        &format!(
            "chip detected: soc={:?} via {} mali={} miui={} ({})",
            soc,
            source,
            mali,
            miui,
            caps.describe()
        ),
    );
    caps
}

use crate::sys::Env;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Chip {
    Qualcomm,
    MediaTek,
    Other,
}

pub fn classify(platform: &str, hardware: &str, maker: &str) -> Chip {
    let all = format!("{platform} {hardware} {maker}").to_lowercase();
    let platform = platform.to_lowercase();
    if all.contains("mediatek") || platform.starts_with("mt") || hardware.starts_with("mt") {
        Chip::MediaTek
    } else if all.contains("qcom") || all.contains("qti") || all.contains("qualcomm") {
        Chip::Qualcomm
    } else {
        Chip::Other
    }
}

pub fn detect(env: &Env) -> Chip {
    let prop = |name| env.run("getprop", &[name]);
    classify(
        &prop("ro.board.platform"),
        &prop("ro.hardware"),
        &prop("ro.soc.manufacturer"),
    )
}

pub fn is_xiaomi(env: &Env) -> bool {
    let m = env
        .run("getprop", &["ro.product.manufacturer"])
        .to_lowercase();
    ["xiaomi", "redmi", "poco"].iter().any(|b| m.contains(b))
}

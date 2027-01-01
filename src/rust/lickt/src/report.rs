use crate::config::{DIR, LOG, ORIGINALS, STATE};
use crate::sys::Env;
use std::fs;

const DEST: &str = "/sdcard/Download/LickT-report.txt";
const SECTION_LIMIT: usize = 128 * 1024;

/// Writes one shareable file for bug reports and returns its path.
pub fn save(env: &Env) -> std::io::Result<String> {
    let mut out = String::from("Licking Thermal report\n");
    for prop in [
        "ro.product.model",
        "ro.build.version.release",
        "ro.board.platform",
        "sys.boot.reason",
        "ro.boot.bootreason",
    ] {
        out += &format!("{prop}: {}\n", env.run("getprop", &[prop]));
    }
    out += &format!("kernel: {}\n", env.run("uname", &["-r"]));

    let mut files: Vec<String> = ["module.prop", "thermal.conf", "AppConfigs.txt", "zpolicy"]
        .iter()
        .map(|name| format!("{DIR}/{name}"))
        .collect();
    files.extend([
        STATE.into(),
        format!("{LOG}.old"),
        LOG.into(),
        ORIGINALS.into(),
    ]);
    // pmsg holds userspace logs, which can contain private data, so it is left out.
    for name in ["console-ramoops*", "dmesg-ramoops*"] {
        files.extend(env.glob(&format!("/sys/fs/pstore/{name}")));
    }
    for path in files {
        let Ok(bytes) = fs::read(env.path(&path)) else {
            continue;
        };
        let tail = &bytes[bytes.len().saturating_sub(SECTION_LIMIT)..];
        out += &format!("\n===== {path} =====\n{}\n", String::from_utf8_lossy(tail));
    }

    let dest = env.path(DEST);
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(dest, out)?;
    Ok(DEST.into())
}

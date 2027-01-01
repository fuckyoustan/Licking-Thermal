use crate::chip::{self, Chip};
use crate::config::DIR;
use crate::sys::Env;
use crate::tweaks;

pub const FILE: &str = "/data/adb/modules/LickingT/originals.backup";

/// Stock state of everything the tweaks change. Read from disk once, then kept in memory.
#[derive(Default)]
pub struct Backup {
    boot: String,
    pub reused: bool,
    pub values: Vec<(String, String)>,
    pub modes: Vec<(String, u32)>,
    pub services: Vec<String>,
    /// The ones running at boot. Only these are started again.
    pub running: Vec<String>,
    pub hal_files: Vec<String>,
    pub joyose: bool,
    pub xiaomi: bool,
}

impl Backup {
    pub fn capture(env: &Env, chip: Chip) -> Self {
        let mut b = Backup {
            boot: boot_id(env),
            ..Default::default()
        };
        for path in tweaks::value_paths(env, chip) {
            // Multi-line reads are status reports, not writable values.
            if let Some(v) = env
                .read(&path)
                .filter(|v| !v.is_empty() && !v.contains('\n'))
            {
                b.values.push((path, v));
            }
        }
        for path in tweaks::mode_paths(env, chip) {
            if let Some(m) = env.mode(&path) {
                b.modes.push((path, m));
            }
        }
        b.services = tweaks::thermal_services(env);
        b.running = b
            .services
            .iter()
            .filter(|s| env.run("getprop", &[&format!("init.svc.{s}")]) == "running")
            .cloned()
            .collect();
        b.hal_files = tweaks::hal_files(env);
        b.joyose = tweaks::has_joyose(env);
        b.xiaomi = chip::is_xiaomi(env);
        b
    }

    /// A backup from this boot is kept: the system may already be tweaked.
    pub fn load_or_capture(env: &Env, chip: Chip) -> Self {
        if let Some(b) = Backup::load(env) {
            if b.boot == boot_id(env) {
                return b;
            }
        }
        let b = Backup::capture(env, chip);
        b.save(env);
        b
    }

    pub fn load(env: &Env) -> Option<Self> {
        let text = env.read(FILE)?;
        let mut b = Backup {
            reused: true,
            ..Default::default()
        };
        for line in text.lines() {
            let f: Vec<&str> = line.splitn(3, '\t').collect();
            match f[..] {
                ["boot", id] => b.boot = id.into(),
                ["value", p, v] => b.values.push((p.into(), v.into())),
                ["mode", p, m] => b
                    .modes
                    .extend(u32::from_str_radix(m, 8).ok().map(|m| (p.into(), m))),
                ["service", s] => b.services.push(s.into()),
                ["running", s] => b.running.push(s.into()),
                ["hal", p] => b.hal_files.push(p.into()),
                ["joyose", v] => b.joyose = v == "1",
                ["xiaomi", v] => b.xiaomi = v == "1",
                _ => {}
            }
        }
        Some(b)
    }

    fn save(&self, env: &Env) {
        let mut out = format!("boot\t{}\n", self.boot);
        out.extend(
            self.values
                .iter()
                .map(|(p, v)| format!("value\t{p}\t{v}\n")),
        );
        out.extend(
            self.modes
                .iter()
                .map(|(p, m)| format!("mode\t{p}\t{m:o}\n")),
        );
        out.extend(self.services.iter().map(|s| format!("service\t{s}\n")));
        out.extend(self.running.iter().map(|s| format!("running\t{s}\n")));
        out.extend(self.hal_files.iter().map(|p| format!("hal\t{p}\n")));
        out.push_str(&format!("joyose\t{}\n", u8::from(self.joyose)));
        out.push_str(&format!("xiaomi\t{}\n", u8::from(self.xiaomi)));
        let _ = std::fs::create_dir_all(env.path(DIR));
        let tmp = env.path(&format!("{FILE}.tmp"));
        if std::fs::write(&tmp, out).is_ok() {
            let _ = std::fs::rename(tmp, env.path(FILE));
        }
    }

    pub fn value_of(&self, path: &str) -> Option<&str> {
        self.values
            .iter()
            .find(|(p, _)| p == path)
            .map(|(_, v)| v.as_str())
    }
}

pub(crate) fn boot_id(env: &Env) -> String {
    env.read("/proc/sys/kernel/random/boot_id")
        .unwrap_or_default()
}

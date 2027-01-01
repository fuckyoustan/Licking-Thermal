use crate::backup::boot_id;
use crate::config::DIR;
use crate::sys::Env;

const FILE: &str = "/data/adb/modules/LickingT/chargebackup.txt";

const BATTERY: &str = "/sys/class/power_supply/battery";

/// Battery current only. Voltage, JEITA temperatures and USB limits protect the
/// cell and the adapter, so they are never written.
const TARGETS: &[&str] = &["constant_charge_current_max", "input_current_limit"];
const CURRENT: u64 = 5_750_000;

/// Battery temperature in tenths of a degree.
const STOP_AT: i32 = 450;
const RESUME_BELOW: i32 = 420;

fn switches(env: &Env) -> Vec<String> {
    let keep = |n: &str| {
        let n = n.to_lowercase();
        ["fast_charge", "boost_mode", "turbo_mode", "fastcharge"]
            .iter()
            .any(|k| n.contains(k))
    };
    let mut found = env.walk("/sys/kernel", &keep);
    found.extend(env.walk("/sys/class", &keep));
    found
}

/// Charger limits follow the plugged adapter, so they are read here and not at boot.
pub fn enable(env: &Env) {
    disable(env);
    let mut nodes: Vec<(String, String)> = Vec::new();
    for name in TARGETS {
        let path = format!("{BATTERY}/{name}");
        let stock = env.read(&path).and_then(|v| v.parse::<u64>().ok());
        if stock.is_some_and(|v| v < CURRENT) {
            nodes.push((path, CURRENT.to_string()));
        }
    }
    nodes.extend(switches(env).into_iter().map(|p| (p, "1".to_string())));
    let mut saved = format!("boot\t{}\n", boot_id(env));
    saved.extend(
        nodes
            .iter()
            .filter_map(|(p, _)| env.read(p).map(|v| format!("{p}\t{v}\n"))),
    );
    let _ = std::fs::create_dir_all(env.path(DIR));
    // Without a backup on disk a crash would leave no way back, so nothing is raised.
    if std::fs::write(env.path(FILE), saved).is_err() {
        return;
    }
    for (p, target) in &nodes {
        env.write(p, target);
    }
}

/// A backup from an earlier boot is dropped: the reboot already reset the charger.
pub fn disable(env: &Env) {
    let Some(saved) = env.read(FILE) else { return };
    let mut lines = saved.lines();
    if lines.next() == Some(&format!("boot\t{}", boot_id(env))) {
        for (p, v) in lines.filter_map(|l| l.split_once('\t')) {
            env.write(p, v);
        }
    }
    let _ = std::fs::remove_file(env.path(FILE));
}

/// Decides when fast charge turns on or off.
#[derive(Default)]
pub struct Controller {
    active: bool,
    hot: bool,
    pending: bool,
}

impl Controller {
    /// Returns the new state when it changes. Heat acts at once, everything else
    /// needs two equal polls so a flapping charger status does nothing.
    pub fn step(&mut self, env: &Env, requested: bool) -> Option<bool> {
        let temp = env
            .read(&format!("{BATTERY}/temp"))
            .and_then(|v| v.parse::<i32>().ok());
        self.hot = match temp {
            Some(t) if t >= STOP_AT => true,
            Some(t) if t < RESUME_BELOW => false,
            Some(_) => self.hot,
            None => true,
        };
        let charging = env.read(&format!("{BATTERY}/status")).as_deref() == Some("Charging");
        let wanted = requested && charging && !self.hot;
        if wanted == self.active {
            self.pending = false;
            return None;
        }
        let urgent = self.active && self.hot;
        if !urgent && !self.pending {
            self.pending = true;
            return None;
        }
        self.pending = false;
        self.active = wanted;
        if wanted {
            enable(env);
        } else {
            disable(env);
        }
        Some(wanted)
    }
}

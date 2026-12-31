use crate::config::DIR;
use crate::sys::Env;

const FILE: &str = "/data/adb/modules/LickingT/chargebackup.txt";

const TARGETS: &[(&str, &str)] = &[
    ("constant_charge_current_max", "5750000"),
    ("input_current_limit", "5750000"),
    ("charge_control_limit", "5750000"),
    ("current_max", "5750000"),
    ("input_voltage_limit", "12500000"),
    ("voltage_max", "12500000"),
    ("siop_level", "100"),
    ("temp_warm", "570"),
    ("temp_hot", "570"),
];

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
    // An existing file means the nodes are already raised.
    if env.read(FILE).is_some() {
        return;
    }
    let mut nodes: Vec<(String, &str)> = Vec::new();
    for &(name, target) in TARGETS {
        nodes.extend(
            env.glob(&format!("/sys/class/power_supply/*/{name}"))
                .into_iter()
                .map(|p| (p, target)),
        );
    }
    nodes.extend(switches(env).into_iter().map(|p| (p, "1")));
    let saved: String = nodes
        .iter()
        .filter_map(|(p, _)| env.read(p).map(|v| format!("{p}\t{v}\n")))
        .collect();
    let _ = std::fs::create_dir_all(env.path(DIR));
    let _ = std::fs::write(env.path(FILE), saved);
    for (p, target) in &nodes {
        env.write(p, target);
    }
}

pub fn disable(env: &Env) {
    let Some(saved) = env.read(FILE) else { return };
    for (p, v) in saved.lines().filter_map(|l| l.split_once('\t')) {
        env.write(p, v);
    }
    let _ = std::fs::remove_file(env.path(FILE));
}

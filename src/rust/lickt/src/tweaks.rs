use crate::backup::Backup;
use crate::chip::{self, Chip};
use crate::config::{Profile, DIR};
use crate::sys::Env;

const THERMAL: &str = "/sys/devices/virtual/thermal";

#[derive(Clone, Copy, PartialEq)]
enum Scope {
    All,
    Qcom,
    Mtk,
    /// Arm Mali GPUs ship on every supported vendor except Qualcomm.
    Mali,
}

impl Scope {
    fn covers(self, chip: Chip) -> bool {
        match self {
            Scope::All => true,
            Scope::Qcom => chip == Chip::Qualcomm,
            Scope::Mtk => chip == Chip::MediaTek,
            Scope::Mali => chip != Chip::Qualcomm,
        }
    }
}

/// (scope, path glob, amature value, aggressive value). Restored from the backup.
#[rustfmt::skip]
const NODES: &[(Scope, &str, &str, &str)] = &[
    (Scope::All, "/proc/sys/kernel/sched_boost", "0", "0"),
    (Scope::All, "/sys/module/thermal/parameters/enabled", "0", "0"),
    (Scope::All, "/sys/module/workqueue/parameters/power_efficient", "N", "N"),
    (Scope::All, "/sys/module/workqueue/parameters/disable_numa", "N", "N"),
    (Scope::All, "/sys/class/power_supply/*/thermal_limit", "0", "0"),
    (Scope::All, "/sys/class/power_supply/*/device/bcl_enabled", "0", "0"),
    (Scope::Qcom, "/sys/module/qpnp_bsi/parameters/bcl_enabled", "0", "0"),
    (Scope::Qcom, "/sys/class/kgsl/kgsl-3d0/throttling", "0", "0"),
    (Scope::Qcom, "/sys/class/kgsl/kgsl-3d0/bus_split", "0", "0"),
    (Scope::Qcom, "/sys/class/kgsl/kgsl-3d0/max_gpuclk", "0", "0"),
    (Scope::Qcom, "/sys/class/kgsl/kgsl-3d0/adreno_idler_active", "0", "0"),
    (Scope::Qcom, "/sys/class/kgsl/kgsl-3d0/thermal_pwrlevel", "0", "0"),
    (Scope::Qcom, "/sys/class/kgsl/kgsl-3d0/force_no_nap", "1", "1"),
    (Scope::Qcom, "/sys/class/kgsl/kgsl-3d0/force_rail_on", "1", "1"),
    (Scope::Qcom, "/sys/class/kgsl/kgsl-3d0/force_bus_on", "1", "1"),
    (Scope::Qcom, "/sys/class/kgsl/kgsl-3d0/force_clk_on", "1", "1"),
    (Scope::Mtk, "/sys/kernel/eara_thermal/enable", "0", "0"),
];

/// (scope, path, amature, aggressive, stock). These nodes read back as reports,
/// so the stock writes are fixed here instead of coming from the backup.
#[rustfmt::skip]
const FIXED: &[(Scope, &str, &str, &str, &str)] = &[
    (Scope::Mtk, "/proc/eem/eem_status", "0", "0", "1"),
    (Scope::Mtk, "/proc/mtk_batoc_throttling/battery_oc_protect_stop", "1", "1", "0"),
    (Scope::Mtk, "/proc/cpufreq/cpufreq_imax_thermal_protect", "0", "0", "1"),
    (Scope::Mtk, "/proc/cpufreq/cpufreq_sched_disable", "1", "1", "0"),
    (Scope::Mtk, "/proc/cpufreq/cpufreq_imax_enable", "1", "2", "0"),
    (Scope::Mtk, "/proc/cpufreq/cpufreq_power_mode", "0", "3", "1"),
    (Scope::Mtk, "/proc/ppm/enabled", "0", "0", "1"),
];

const GPU_LIMITS: &[&str] = &[
    "ignore_batt_oc",
    "ignore_batt_percent",
    "ignore_low_batt",
    "ignore_thermal_protect",
    "ignore_pbm_limited",
];
const PPM_POLICIES: &[u8] = &[2, 3, 4, 6, 7];

/// MediaTek trip tables: (node, sysrst name, polling ms).
const TRIPS: &[(&str, &str, u32)] = &[
    ("tzcpu", "mtktscpu-sysrst", 200),
    ("tzpmic", "mtktspmic-sysrst", 1000),
    ("tzbattery", "mtktsbattery-sysrst", 1000),
    ("tzpa", "mtk-cl-kshutdown00", 2000),
    ("tzcharger", "mtktscharger-sysrst", 2000),
    ("tzwmt", "mtktswmt-sysrst", 1000),
    ("tzbts", "mtktsAP-sysrst", 1000),
    ("tzbtsnrpa", "mtk-cl-kshutdown01", 1000),
    ("tzbtspa", "mtk-cl-kshutdown02", 1000),
];

fn zones(env: &Env, file: &str) -> Vec<String> {
    env.glob(&format!("/sys/class/thermal/thermal_zone*/{file}"))
}

fn msm_thermal(env: &Env) -> Vec<String> {
    env.walk("/sys/module", &|n| n == "enabled")
        .into_iter()
        .filter(|p| p.contains("msm_thermal"))
        .collect()
}

fn mali_locks(env: &Env) -> Vec<String> {
    ["tmu", "throttling*", "tripping"]
        .iter()
        .flat_map(|f| env.glob(&format!("/sys/devices/*.mali/{f}")))
        .collect()
}

pub fn value_paths(env: &Env, chip: Chip) -> Vec<String> {
    let mut paths: Vec<String> = NODES
        .iter()
        .filter(|n| n.0.covers(chip))
        .flat_map(|n| env.glob(n.1))
        .collect();
    paths.extend(zones(env, "policy"));
    paths.extend(env.glob(&format!("{THERMAL}/thermal_zone*/mode")));
    paths.extend(env.walk(THERMAL, &|n| n == "thm_enable"));
    if chip == Chip::Qualcomm {
        paths.extend(msm_thermal(env));
    }
    paths.extend(panic_paths(env));
    paths.push("/proc/sys/kernel/printk".into());
    paths.push("/proc/sys/kernel/printk_devkmsg".into());
    paths
}

pub fn mode_paths(env: &Env, chip: Chip) -> Vec<String> {
    let mut paths = env.walk(THERMAL, &|_| true);
    paths.extend(value_paths(env, chip));
    if Scope::Mali.covers(chip) {
        paths.extend(mali_locks(env));
    }
    paths
}

/// Init services with "thermal" in their name.
pub fn thermal_services(env: &Env) -> Vec<String> {
    let mut names: Vec<String> = ["/system", "/system_ext", "/vendor", "/odm", "/product"]
        .iter()
        .flat_map(|root| env.walk(&format!("{root}/etc/init"), &|n| n.ends_with(".rc")))
        .filter_map(|rc| env.read(&rc))
        .flat_map(|text| {
            text.lines()
                .filter_map(|l| {
                    l.strip_prefix("service ")?
                        .split_whitespace()
                        .next()
                        .map(String::from)
                })
                .collect::<Vec<_>>()
        })
        .filter(|name| name.to_lowercase().contains("thermal"))
        .collect();
    names.sort();
    names.dedup();
    names
}

/// Libraries and configs that the HAL disable option covers with an empty file.
pub fn hal_files(env: &Env) -> Vec<String> {
    let keep = |n: &str| {
        let n = n.to_lowercase();
        (n.contains("thermal") || n.contains("throttl")) && !n.ends_with(".rc")
    };
    ["/system/lib", "/system/lib64", "/vendor"]
        .iter()
        .flat_map(|d| env.walk(d, &keep))
        .collect()
}

pub fn has_joyose(env: &Env) -> bool {
    env.run(
        "pm",
        &["list", "packages", "--user", "0", "com.xiaomi.joyose"],
    )
    .contains("joyose")
}

fn mqs(env: &Env, verb: &str, service: &str) {
    env.run(
        "service",
        &[
            "call",
            "miui.mqsas.IMQSNative",
            "21",
            "i32",
            "1",
            "s16",
            verb,
            "i32",
            "1",
            "s16",
            service,
            "s16",
            "/dev/null",
            "i32",
            "1",
        ],
    );
}

pub fn set_policy(env: &Env, policy: &str) {
    for p in zones(env, "policy") {
        env.write(&p, policy);
    }
}

pub fn apply(env: &Env, chip: Chip, profile: &Profile, backup: &Backup) {
    let level = |amature: &'static str, aggressive: &'static str| {
        if profile.aggressive {
            aggressive
        } else {
            amature
        }
    };
    if let Some(policy) = &profile.policy {
        set_policy(env, policy);
    }
    for &(scope, pattern, amature, aggressive) in NODES {
        if scope.covers(chip) {
            for p in env.glob(pattern) {
                env.write(&p, level(amature, aggressive));
            }
        }
    }
    for &(scope, path, amature, aggressive, _) in FIXED {
        if scope.covers(chip) {
            env.write(path, level(amature, aggressive));
        }
    }
    env.run("cmd", &["thermalservice", "override-status", "0"]);

    if chip == Chip::MediaTek {
        for &setting in GPU_LIMITS {
            env.write(
                "/proc/gpufreq/gpufreq_power_limited",
                &format!("{setting} 1"),
            );
        }
        for i in PPM_POLICIES {
            env.write("/proc/ppm/policy_status", &format!("{i} 0"));
        }
        write_trips(env, level("120", "125"), "no-cooler");
    }
    if chip == Chip::Qualcomm {
        for p in msm_thermal(env) {
            match env.read(&p).as_deref() {
                Some("Y") => env.write(&p, "N"),
                Some("1") => env.write(&p, "0"),
                _ => {}
            }
        }
    }
    if Scope::Mali.covers(chip) {
        for p in mali_locks(env) {
            env.chmod(&p, 0);
        }
    }

    // Services go down before their libraries are covered.
    let xiaomi = chip::is_xiaomi(env);
    if xiaomi {
        if backup.joyose {
            env.run(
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
        for s in &backup.services {
            mqs(env, "stop", s);
        }
    }
    if profile.aggressive {
        for s in &backup.services {
            env.run("setprop", &["ctl.stop", s]);
        }
    }
    if profile.disable_hal {
        let empty = env.path(&format!("{DIR}/FuckingThermal"));
        let _ = std::fs::write(&empty, "");
        for target in &backup.hal_files {
            env.bind(&empty, target);
        }
    }

    if profile.kill_zone {
        for p in env.walk(THERMAL, &|_| true) {
            env.chmod(&p, 0);
        }
    } else {
        for p in env.glob(&format!("{THERMAL}/thermal_zone*/mode")) {
            env.write(&p, "disabled");
        }
        for p in env.walk(THERMAL, &|n| n == "thm_enable") {
            env.write(&p, "0");
        }
        let fake = env.path(&format!("{DIR}/FuckTemp"));
        let _ = std::fs::write(&fake, "30000");
        for p in env.glob(&format!("{THERMAL}/thermal_zone*/temp")) {
            env.bind(&fake, &p);
        }
    }

    for p in env.glob("/sys/devices/system/cpu/cpu*/online") {
        if env.read(&p).as_deref() == Some("0") {
            env.write(&p, "1");
        }
    }
}

/// Returns the system to the backed-up state. Safe to call more than once.
pub fn restore(env: &Env, chip: Chip, backup: &Backup, policy: Option<&str>) {
    for p in env.glob(&format!("{THERMAL}/thermal_zone*/temp")) {
        env.unbind(&p);
    }
    for target in &backup.hal_files {
        env.unbind(target);
    }
    for (path, value) in &backup.values {
        // Panic settings belong to their own switch, not to the game profile.
        if !is_panic_setting(path) {
            env.write(path, value);
        }
    }
    for &(scope, path, _, _, stock) in FIXED {
        if scope.covers(chip) {
            env.write(path, stock);
        }
    }
    if chip == Chip::MediaTek {
        for &setting in GPU_LIMITS {
            env.write(
                "/proc/gpufreq/gpufreq_power_limited",
                &format!("{setting} 0"),
            );
        }
        for i in PPM_POLICIES {
            env.write("/proc/ppm/policy_status", &format!("{i} 1"));
        }
        write_trips(env, "117", "cpu_heavy");
    }
    if let Some(policy) = policy {
        set_policy(env, policy);
    }
    // Modes go last: writing to a read-only node adds its write bit.
    for (path, mode) in &backup.modes {
        env.chmod(path, *mode);
    }
    env.run("cmd", &["thermalservice", "reset"]);

    let xiaomi = chip::is_xiaomi(env);
    for s in &backup.services {
        if xiaomi {
            mqs(env, "start", s);
        }
        env.run("setprop", &["ctl.start", s]);
    }
    if xiaomi && backup.joyose {
        env.run("cmd", &["package", "install-existing", "com.xiaomi.joyose"]);
    }
}

fn write_trips(env: &Env, limit: &str, cooler: &str) {
    let coolers = vec![format!("0 0 {cooler}"); 9].join(" ");
    for &(node, name, poll) in TRIPS {
        env.write(
            &format!("/proc/driver/thermal/{node}"),
            &format!("1 {limit}000 0 {name} {coolers} {poll}"),
        );
    }
}

fn is_panic_name(n: &str) -> bool {
    n.contains("panic")
        || [
            "exception-trace",
            "sched_schedstats",
            "tracing_on",
            "log_ecn_error",
            "snapshot_crashdumper",
            "use_spi_crc",
        ]
        .contains(&n)
}

fn is_panic_setting(path: &str) -> bool {
    path.starts_with("/proc/sys/kernel/printk")
        || path.rsplit('/').next().is_some_and(is_panic_name)
}

pub fn panic_paths(env: &Env) -> Vec<String> {
    let keep = is_panic_name;
    let mut paths = env.walk("/proc/sys", &keep);
    paths.extend(env.walk("/sys", &keep));
    paths
}

pub fn set_panic(env: &Env, disable: bool, backup: &Backup) {
    let mut paths = panic_paths(env);
    paths.push("/proc/sys/kernel/printk".into());
    paths.push("/proc/sys/kernel/printk_devkmsg".into());
    for p in paths {
        let off = match p.as_str() {
            "/proc/sys/kernel/printk" => "0 0 0 0",
            "/proc/sys/kernel/printk_devkmsg" => "off",
            _ => "0",
        };
        match (disable, backup.value_of(&p)) {
            (true, _) => env.write(&p, off),
            (false, Some(stock)) => env.write(&p, stock),
            (false, None) => {}
        }
    }
}

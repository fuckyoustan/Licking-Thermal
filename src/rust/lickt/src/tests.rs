use crate::backup::Backup;
use crate::chip::{self, Chip};
use crate::config::{Config, Profile};
use crate::monitor::{parse_recents, Decider};
use crate::sys::Env;
use crate::tweaks;
use std::fs;
use std::os::unix::fs::PermissionsExt;

const SCHED: &str = "/proc/sys/kernel/sched_boost";
const KGSL: &str = "/sys/class/kgsl/kgsl-3d0/throttling";
const EEM: &str = "/proc/eem/eem_status";
const ZMODE: &str = "/sys/devices/virtual/thermal/thermal_zone0/mode";
const ZTEMP: &str = "/sys/devices/virtual/thermal/thermal_zone0/temp";

fn fake(name: &str) -> Env {
    let dir = std::env::temp_dir().join(format!("lickt-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let env = Env::fake(dir);
    for (p, v) in [
        (SCHED, "0"),
        (KGSL, "1"),
        (EEM, "1"),
        (ZMODE, "enabled"),
        (ZTEMP, "41000"),
    ] {
        put(&env, p, v);
    }
    put(&env, "/proc/sys/kernel/random/boot_id", "boot-a");
    env
}

fn put(env: &Env, path: &str, value: &str) {
    let p = env.path(path);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, value).unwrap();
}

fn get(env: &Env, path: &str) -> String {
    fs::read_to_string(env.path(path))
        .unwrap()
        .trim()
        .to_string()
}

fn aggressive(hal: bool) -> Profile {
    Profile {
        aggressive: true,
        kill_zone: false,
        disable_hal: hal,
        policy: None,
    }
}

#[test]
fn chip_is_detected_from_properties() {
    assert_eq!(chip::classify("lahaina", "qcom", "QTI"), Chip::Qualcomm);
    assert_eq!(
        chip::classify("mt6893", "mt6893", "Mediatek"),
        Chip::MediaTek
    );
    assert_eq!(chip::classify("gs201", "tensor", "Google"), Chip::Other);
}

#[test]
fn only_the_detected_chip_is_touched() {
    let env = fake("chip");
    let backup = Backup::capture(&env, Chip::Qualcomm);
    tweaks::apply(&env, Chip::Qualcomm, &aggressive(false), &backup);
    assert_eq!(get(&env, KGSL), "0");
    assert_eq!(get(&env, EEM), "1");
}

#[test]
fn restore_returns_original_values_and_modes() {
    let env = fake("restore");
    fs::set_permissions(env.path(ZTEMP), fs::Permissions::from_mode(0o440)).unwrap();
    let backup = Backup::capture(&env, Chip::Qualcomm);
    let profile = Profile {
        kill_zone: true,
        ..aggressive(false)
    };
    tweaks::apply(&env, Chip::Qualcomm, &profile, &backup);
    tweaks::restore(&env, Chip::Qualcomm, &backup, None);
    assert_eq!(get(&env, SCHED), "0");
    assert_eq!(get(&env, KGSL), "1");
    let mode = fs::metadata(env.path(ZTEMP)).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o440);
}

#[test]
fn backup_is_not_overwritten_within_the_same_boot() {
    let env = fake("sameboot");
    let first = Backup::load_or_capture(&env, Chip::Qualcomm);
    put(&env, KGSL, "0");
    let second = Backup::load_or_capture(&env, Chip::Qualcomm);
    assert!(second.reused);
    assert_eq!(first.value_of(KGSL), second.value_of(KGSL));
    put(&env, "/proc/sys/kernel/random/boot_id", "boot-b");
    assert!(!Backup::load_or_capture(&env, Chip::Qualcomm).reused);
}

#[test]
fn restore_works_from_memory_after_the_file_is_gone() {
    let env = fake("memory");
    let backup = Backup::load_or_capture(&env, Chip::Qualcomm);
    fs::remove_file(env.path(crate::backup::FILE)).unwrap();
    tweaks::apply(&env, Chip::Qualcomm, &aggressive(false), &backup);
    tweaks::restore(&env, Chip::Qualcomm, &backup, None);
    assert_eq!(get(&env, KGSL), "1");
}

#[test]
fn a_mounted_target_is_not_mounted_again() {
    let env = fake("mount");
    put(&env, "/vendor/lib64/libthermal.so", "x");
    let target = env.path("/vendor/lib64/libthermal.so");
    put(
        &env,
        "/proc/self/mountinfo",
        &format!("1 1 0:1 / {} rw - tmpfs t rw\n", target.display()),
    );
    let backup = Backup::capture(&env, Chip::Qualcomm);
    tweaks::apply(&env, Chip::Qualcomm, &aggressive(true), &backup);
    assert!(!env
        .calls()
        .iter()
        .any(|c| c.starts_with("mount ") && c.contains("libthermal")));
}

#[test]
fn only_running_thermal_services_are_stopped_and_restarted() {
    let env = fake("svc")
        .reply("getprop init.svc.thermal-engine", "running")
        .reply("getprop init.svc.miuibooster", "running");
    put(
        &env,
        "/vendor/etc/init/a.rc",
        "service thermal-engine /vendor/bin/te\nservice miuibooster /system/bin/mb\n",
    );
    let backup = Backup::capture(&env, Chip::Qualcomm);
    tweaks::apply(&env, Chip::Qualcomm, &aggressive(false), &backup);
    tweaks::restore(&env, Chip::Qualcomm, &backup, None);
    let calls = env.calls().join("\n");
    assert!(calls.contains("setprop ctl.stop thermal-engine"));
    assert!(calls.contains("setprop ctl.start thermal-engine"));
    assert!(!calls.contains("miuibooster"));
}

#[test]
fn a_game_is_still_detected_behind_a_popup_app() {
    let out = "  * Recent #0: Task{a}\n    realActivity={com.whatsapp/com.whatsapp.Main}\n  * Recent #1: Task{b}\n    realActivity=com.new.game/.Main\n  * Recent #2: Task{c}\n    realActivity={com.old.game/.Main}\n";
    let recent = parse_recents(out).unwrap();
    assert_eq!(recent, ["com.whatsapp", "com.new.game", "com.old.game"]);
    let cfg = Config::parse("", "", "com.old.game\ncom.new.game\n", "");
    assert_eq!(
        cfg.first_game(&recent).map(|(pkg, _)| pkg),
        Some("com.new.game")
    );
}

#[test]
fn a_failed_dumpsys_is_not_an_empty_recents_list() {
    assert_eq!(parse_recents(""), None);
    assert_eq!(
        parse_recents("ACTIVITY MANAGER RECENT TASKS"),
        Some(Vec::new())
    );
}

#[test]
fn a_change_needs_two_equal_polls_and_same_profile_is_ignored() {
    let mut d = Decider::default();
    let a = Some(aggressive(false));
    assert_eq!(d.step(a.clone()), None);
    assert_eq!(d.step(a.clone()), Some(a.clone()));
    assert_eq!(d.step(a.clone()), None);
    assert_eq!(d.step(None), None);
    assert_eq!(d.step(a.clone()), None);
    assert_eq!(d.step(None), None);
    assert_eq!(d.step(None), Some(None));
}

#[test]
fn per_app_entry_overrides_global_config() {
    let cfg = Config::parse(
        "MODE=auto\nHAL=0\nZONE=1\nAggHal=0\n",
        "com.a:1:step_wise:0:1\n",
        "com.a\ncom.b\n",
        "",
    );
    assert_eq!(
        cfg.profile_for("com.a"),
        Some(Profile {
            aggressive: true,
            kill_zone: false,
            disable_hal: true,
            policy: Some("step_wise".into())
        })
    );
    assert_eq!(
        cfg.profile_for("com.b"),
        Some(Profile {
            aggressive: false,
            kill_zone: true,
            disable_hal: false,
            policy: None
        })
    );
    assert_eq!(cfg.profile_for("com.c"), None);
}

#[test]
fn read_only_nodes_stay_read_only_after_restore() {
    let env = fake("ro");
    put(&env, "/sys/class/thermal/thermal_zone0/policy", "step_wise");
    fs::set_permissions(
        env.path("/sys/class/thermal/thermal_zone0/policy"),
        fs::Permissions::from_mode(0o444),
    )
    .unwrap();
    let backup = Backup::capture(&env, Chip::Qualcomm);
    let profile = Profile {
        policy: Some("user_space".into()),
        ..aggressive(false)
    };
    tweaks::apply(&env, Chip::Qualcomm, &profile, &backup);
    tweaks::restore(&env, Chip::Qualcomm, &backup, None);
    assert_eq!(
        get(&env, "/sys/class/thermal/thermal_zone0/policy"),
        "step_wise"
    );
    assert_eq!(
        env.mode("/sys/class/thermal/thermal_zone0/policy"),
        Some(0o444)
    );
}

#[test]
fn fast_charge_restores_the_values_seen_before_it() {
    let env = fake("charge");
    let node = "/sys/class/power_supply/battery/current_max";
    put(&env, node, "1500000");
    crate::charge::enable(&env);
    assert_eq!(get(&env, node), "5750000");
    crate::charge::enable(&env);
    crate::charge::disable(&env);
    assert_eq!(get(&env, node), "1500000");
}

#[test]
fn joyose_is_reinstalled_only_if_it_was_installed_at_backup() {
    let env = fake("joyose").reply("getprop ro.product.manufacturer", "Xiaomi");
    let backup = Backup::capture(&env, Chip::Qualcomm);
    tweaks::restore(&env, Chip::Qualcomm, &backup, None);
    assert!(!env.calls().iter().any(|c| c.contains("install-existing")));
}

#[test]
fn mounts_are_found_through_a_symlinked_directory() {
    let env = fake("symlink");
    put(&env, "/system/vendor/lib/libthermal.so", "x");
    std::os::unix::fs::symlink(env.path("/system/vendor"), env.path("/vendor")).unwrap();
    let real = fs::canonicalize(env.path("/system/vendor/lib/libthermal.so")).unwrap();
    put(
        &env,
        "/proc/self/mountinfo",
        &format!("1 1 0:1 / {} rw - tmpfs t rw\n", real.display()),
    );
    assert_eq!(env.mount_depth("/vendor/lib/libthermal.so"), 1);
}

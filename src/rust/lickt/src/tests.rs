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
    fs::remove_file(env.path(crate::config::ORIGINALS)).unwrap();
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
        r#"{"com.a":{"aggressive":true,"policy":"step_wise","kill_zone":false,"disable_hal":true}}"#,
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

#[test]
fn hal_files_are_covered_before_the_service_is_stopped() {
    let env = fake("order");
    put(&env, "/vendor/lib64/libthermal.so", "x");
    put(
        &env,
        "/vendor/etc/init/a.rc",
        "service thermal-hal /vendor/bin/hw/t\n",
    );
    let backup = Backup::capture(&env, Chip::MediaTek);
    tweaks::apply(&env, Chip::MediaTek, &aggressive(true), &backup);
    let calls = env.calls();
    let at = |needle: &str| calls.iter().position(|c| c.contains(needle)).unwrap();
    assert!(at("libthermal.so") < at("setprop ctl.stop thermal-hal"));
}

#[test]
fn a_service_is_matched_by_its_binary_path_and_stopped_even_if_idle() {
    let env = fake("hal-path");
    put(
        &env,
        "/vendor/etc/init/a.rc",
        "service vendor.hal-2-0 /vendor/bin/hw/android.hardware.thermal@2.0-service.mtk\n",
    );
    let backup = Backup::capture(&env, Chip::MediaTek);
    tweaks::apply(&env, Chip::MediaTek, &aggressive(false), &backup);
    tweaks::restore(&env, Chip::MediaTek, &backup, None);
    let calls = env.calls().join("\n");
    assert!(calls.contains("setprop ctl.stop vendor.hal-2-0"));
    assert!(!calls.contains("setprop ctl.start vendor.hal-2-0"));
}

#[test]
fn description_and_notification_carry_the_v15_emoji() {
    let env = fake("emoji");
    let prop = "/data/adb/modules/LickingT/module.prop";
    put(&env, prop, "description=Lick it\n");
    crate::status::publish(&env, true);
    assert_eq!(get(&env, prop), "description=[ ✨ Running ] Lick it");
    crate::status::publish(&env, false);
    assert_eq!(get(&env, prop), "description=[ 😴 Balance Mode ] Lick it");
    crate::status::notify(&env, "Tag", &crate::status::applied(true, "com.a"));
    let call = env.calls().pop().unwrap();
    assert!(call.contains("'Licking Thermal 💦' 'Tag' '🚀 Aggressive mode Apply for com.a'"));
}

#[test]
fn screen_is_off_only_after_the_backlight_has_been_seen_on() {
    let env = fake("screen");
    let node = "/sys/class/backlight/panel/brightness";
    put(&env, node, "0");
    let mut screen = crate::monitor::Screen::find(&env);
    // A node that never leaves zero is not wired to the panel.
    assert!(!screen.is_off(&env));
    put(&env, node, "800");
    assert!(!screen.is_off(&env));
    put(&env, node, "0");
    assert!(screen.is_off(&env));
}

#[test]
fn apply_and_restore_do_not_query_the_manufacturer_again() {
    let env = fake("xiaomi").reply("getprop ro.product.manufacturer", "Xiaomi");
    let backup = Backup::capture(&env, Chip::Qualcomm);
    let before = env.calls().len();
    tweaks::apply(&env, Chip::Qualcomm, &aggressive(false), &backup);
    tweaks::restore(&env, Chip::Qualcomm, &backup, None);
    assert!(backup.xiaomi);
    assert!(!env.calls()[before..]
        .iter()
        .any(|c| c.starts_with("getprop")));
}

/// Needs a private mount namespace: `unshare -m cargo test -- --ignored`.
#[test]
#[ignore]
fn real_bind_and_unbind_use_the_kernel() {
    let dir = std::env::temp_dir().join(format!("lickt-real-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let (source, target) = (dir.join("src"), dir.join("dst"));
    fs::write(&source, "empty").unwrap();
    fs::write(&target, "stock").unwrap();
    let env = Env::real();
    let targets = [target.display().to_string()];
    env.bind_all(&source, &targets);
    env.bind_all(&source, &targets);
    assert_eq!(env.mount_depth(&targets[0]), 1);
    assert_eq!(fs::read_to_string(&target).unwrap(), "empty");
    env.unbind_all(&targets);
    assert_eq!(fs::read_to_string(&target).unwrap(), "stock");
}

const BAT: &str = "/sys/class/power_supply/battery";

fn charger(name: &str) -> Env {
    let env = fake(name);
    for (node, v) in [
        ("status", "Charging"),
        ("temp", "350"),
        ("voltage_max", "4450000"),
        ("temp_warm", "450"),
        ("charge_control_limit", "0"),
        ("constant_charge_current_max", "3000000"),
        ("input_current_limit", "2000000"),
    ] {
        put(&env, &format!("{BAT}/{node}"), v);
    }
    put(&env, "/sys/class/power_supply/usb/current_max", "500000");
    env
}

fn current(env: &Env) -> String {
    get(env, &format!("{BAT}/constant_charge_current_max"))
}

#[test]
fn fast_charge_raises_only_the_battery_current() {
    let env = charger("only-current");
    crate::charge::enable(&env);
    assert_eq!(current(&env), "5750000");
    assert_eq!(get(&env, &format!("{BAT}/input_current_limit")), "5750000");
    for (node, stock) in [
        ("voltage_max", "4450000"),
        ("temp_warm", "450"),
        ("charge_control_limit", "0"),
    ] {
        assert_eq!(get(&env, &format!("{BAT}/{node}")), stock, "{node}");
    }
    assert_eq!(
        get(&env, "/sys/class/power_supply/usb/current_max"),
        "500000"
    );
    crate::charge::disable(&env);
    assert_eq!(current(&env), "3000000");
}

#[test]
fn a_higher_stock_limit_is_not_lowered() {
    let env = charger("higher");
    put(
        &env,
        &format!("{BAT}/constant_charge_current_max"),
        "8000000",
    );
    crate::charge::enable(&env);
    assert_eq!(current(&env), "8000000");
}

#[test]
fn a_flapping_status_changes_nothing() {
    let env = charger("flap");
    let mut c = crate::charge::Controller::default();
    for i in 0..8 {
        let status = if i % 2 == 0 {
            "Charging"
        } else {
            "Not charging"
        };
        put(&env, &format!("{BAT}/status"), status);
        assert_eq!(c.step(&env, true), None);
    }
    assert_eq!(current(&env), "3000000");
}

#[test]
fn hot_battery_stops_fast_charge_at_once_and_waits_to_cool() {
    let env = charger("hot");
    let mut c = crate::charge::Controller::default();
    assert_eq!(c.step(&env, true), None);
    assert_eq!(c.step(&env, true), Some(true));
    put(&env, &format!("{BAT}/temp"), "450");
    assert_eq!(c.step(&env, true), Some(false));
    assert_eq!(current(&env), "3000000");
    put(&env, &format!("{BAT}/temp"), "430");
    assert_eq!(c.step(&env, true), None);
    assert_eq!(c.step(&env, true), None);
    put(&env, &format!("{BAT}/temp"), "419");
    assert_eq!(c.step(&env, true), None);
    assert_eq!(c.step(&env, true), Some(true));
}

#[test]
fn unknown_battery_temperature_keeps_fast_charge_off() {
    let env = charger("no-temp");
    fs::remove_file(env.path(&format!("{BAT}/temp"))).unwrap();
    let mut c = crate::charge::Controller::default();
    c.step(&env, true);
    assert_eq!(c.step(&env, true), None);
}

#[test]
fn a_charge_backup_from_another_boot_is_discarded() {
    let env = charger("stale");
    crate::charge::enable(&env);
    put(&env, "/proc/sys/kernel/random/boot_id", "boot-b");
    put(
        &env,
        &format!("{BAT}/constant_charge_current_max"),
        "1000000",
    );
    crate::charge::disable(&env);
    assert_eq!(current(&env), "1000000");
    crate::charge::enable(&env);
    assert_eq!(current(&env), "5750000");
}

#[test]
fn runtime_files_live_under_adb_config() {
    let env = charger("layout");
    crate::status::publish(&env, true);
    crate::backup::Backup::load_or_capture(&env, Chip::Qualcomm);
    crate::charge::enable(&env);
    for file in ["API/CurrentState", "originals.backup", "chargebackup.txt"] {
        let path = format!("/data/adb/.config/LickingT/{file}");
        assert!(env.path(&path).is_file(), "{file}");
    }
}

#[test]
fn report_gathers_logs_config_and_last_crash() {
    let env = fake("report")
        .reply("getprop ro.product.model", "Redmi Test")
        .reply("getprop sys.boot.reason", "kernel_panic");
    put(&env, "/data/adb/.config/LickingT/thermal.conf", "MODE=auto");
    put(
        &env,
        "/data/adb/.config/LickingT/debug/LickT.log.old",
        "older line",
    );
    put(
        &env,
        "/data/adb/.config/LickingT/debug/LickT.log",
        "newer line",
    );
    put(
        &env,
        "/sys/fs/pstore/console-ramoops-0",
        "Kernel panic - not syncing",
    );
    put(
        &env,
        "/sys/fs/pstore/pmsg-ramoops-0",
        "private userspace text",
    );
    fs::write(
        env.path("/sys/fs/pstore/dmesg-ramoops-0"),
        b"oops \xff\xfe end",
    )
    .unwrap();

    let path = crate::report::save(&env).unwrap();
    assert_eq!(path, "/sdcard/Download/LickT-report.txt");
    let text = fs::read_to_string(env.path(&path)).unwrap();
    for part in [
        "Redmi Test",
        "kernel_panic",
        "MODE=auto",
        "older line",
        "newer line",
        "Kernel panic - not syncing",
        "oops ",
    ] {
        assert!(text.contains(part), "{part}");
    }
    assert!(!text.contains("private userspace text"));
    assert!(text.find("older line") < text.find("newer line"));
}

#[test]
fn report_keeps_only_the_end_of_a_huge_crash_log() {
    let env = fake("report-huge");
    let huge = format!("START{}END", "x".repeat(400 * 1024));
    put(&env, "/sys/fs/pstore/console-ramoops-0", &huge);
    let text = fs::read_to_string(env.path(&crate::report::save(&env).unwrap())).unwrap();
    assert!(text.contains("END") && !text.contains("START"));
}

const OLD: &str = "/data/adb/modules/LickingT";
const NEW: &str = "/data/adb/modules_update/LickingT";
const CFG: &str = "/data/adb/.config/LickingT";

#[test]
fn migration_converts_old_app_configs_and_keeps_settings() {
    let env = fake("migrate");
    put(&env, &format!("{OLD}/thermal.conf"), "MODE=static");
    put(&env, &format!("{OLD}/zpolicy"), "step_wise");
    put(
        &env,
        &format!("{OLD}/AppConfigs.txt"),
        "com.a:1:step_wise:0:1\ncom.b:0:\n\n",
    );
    put(
        &env,
        &format!("{OLD}/PornArchive/PornCategories.txt"),
        "com.manual\n",
    );
    put(
        &env,
        &format!("{NEW}/PornArchive/PornCategories.txt"),
        "com.detected\n\n",
    );

    crate::migrate::run(&env, OLD, NEW).unwrap();

    assert_eq!(get(&env, &format!("{CFG}/thermal.conf")), "MODE=static");
    assert_eq!(get(&env, &format!("{CFG}/zpolicy")), "step_wise");
    assert_eq!(
        get(&env, &format!("{CFG}/gamelist/PornCategories.txt")),
        "com.detected\ncom.manual"
    );
    let json: serde_json::Value =
        serde_json::from_str(&get(&env, &format!("{CFG}/gamelist/AppConfigs.json"))).unwrap();
    assert_eq!(
        json,
        serde_json::json!({
            "com.a": {"aggressive": true, "policy": "step_wise", "kill_zone": false, "disable_hal": true},
            "com.b": {"aggressive": false, "policy": ""},
        })
    );
}

#[test]
fn a_later_update_does_not_overwrite_saved_settings() {
    let env = fake("migrate-again");
    put(&env, &format!("{CFG}/thermal.conf"), "MODE=auto");
    put(&env, &format!("{CFG}/gamelist/AppConfigs.json"), "{}");
    put(
        &env,
        &format!("{CFG}/gamelist/PornCategories.txt"),
        "com.kept\n",
    );
    put(&env, &format!("{OLD}/thermal.conf"), "MODE=static");
    put(&env, &format!("{OLD}/AppConfigs.txt"), "com.a:1:x\n");
    put(
        &env,
        &format!("{OLD}/PornArchive/PornCategories.txt"),
        "com.removed\n",
    );

    crate::migrate::run(&env, OLD, NEW).unwrap();

    assert_eq!(get(&env, &format!("{CFG}/thermal.conf")), "MODE=auto");
    assert_eq!(get(&env, &format!("{CFG}/gamelist/AppConfigs.json")), "{}");
    assert_eq!(
        get(&env, &format!("{CFG}/gamelist/PornCategories.txt")),
        "com.kept"
    );
}

#[test]
fn a_broken_json_file_leaves_listed_games_on_the_global_profile() {
    let cfg = Config::parse("HAL=1", "{not json", "com.a\n", "");
    assert_eq!(cfg.profile_for("com.a"), Some(cfg.global_profile()));
}

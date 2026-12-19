use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::aggressive;
use crate::amature;
use crate::balance;
use crate::chip;
use crate::universal;
use crate::util::*;

const CONF: &str = "/data/adb/modules/LickingT/thermal.conf";
const ZPOLICY: &str = "/data/adb/modules/LickingT/zpolicy";
const STATE_FILE: &str = "/data/adb/modules/LickingT/CurrentState";
const APP_CONFIGS: &str = "/data/adb/modules/LickingT/AppConfigs.txt";
const PORN_CATEGORIES: &str = "/data/adb/modules/LickingT/PornArchive/PornCategories.txt";
const MODULE_PROP: &str = "/data/adb/modules/LickingT/module.prop";
const PIDFILE: &str = "/data/adb/modules/LickingT/daemon.pid";
const CHARGE_BACKUP: &str = "/data/adb/modules/LickingT/chargebackup.txt";
const HAL_STATE: &str = "/data/adb/modules/LickingT/CurrentHalState";
const AGGHAL_STATE: &str = "/data/adb/modules/LickingT/CurrentAggHalState";
const DEFAULT_GRACE_SECONDS: u64 = 30;

fn conf_get(key: &str) -> String {
    let text = fs::read_to_string(CONF).unwrap_or_default();
    for line in text.lines() {
        let line = line.trim();
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        if k.trim() == key {
            return v.trim().trim_matches('"').trim_matches('\'').to_string();
        }
    }
    String::new()
}

fn notify(title: &str, msg: &str) {
    log("INFO", &format!("notify: '{}' / '{}'", title, msg));
    run(
        "su",
        &[
            "-lp",
            "2000",
            "-c",
            &format!(
                "cmd notification post -S bigtext -t 'Licking Thermal 💦' '{}' '{}'",
                title, msg
            ),
        ],
    );
}

fn extract_package(raw: &str) -> String {
    raw.trim()
        .trim_start_matches(['{', ' '])
        .split('/')
        .next()
        .unwrap_or("")
        .trim_end_matches(['}', ' '])
        .trim()
        .to_string()
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Profile {
    package: String,
    hal: String,
    policy: String,
    zone: String,
    agghal: String,
}

impl Profile {
    fn new(package: &str, hal: &str, policy: &str, zone: &str, agghal: &str) -> Self {
        Self {
            package: package.to_string(),
            hal: hal.to_string(),
            policy: policy.to_string(),
            zone: zone.to_string(),
            agghal: agghal.to_string(),
        }
    }

    fn needs_restore_before(&self, next: &Self) -> bool {
        self != next
    }
}

fn push_unique(packages: &mut Vec<String>, package: String) {
    if !package.is_empty() && !packages.iter().any(|existing| existing == &package) {
        packages.push(package);
    }
}

fn package_from_line(line: &str) -> String {
    line.split_whitespace()
        .find(|token| token.contains('/') && !token.starts_with('{'))
        .map(|token| {
            let token = token
                .split_once("Window{")
                .map(|(_, value)| value)
                .unwrap_or(token)
                .trim_end_matches('}');
            extract_package(token)
        })
        .unwrap_or_default()
}

fn parse_focused_packages(dump: &str) -> Vec<String> {
    let mut top = Vec::new();
    let mut resumed = Vec::new();
    let mut current_focus = Vec::new();
    let mut focused_app = Vec::new();

    for line in dump.lines() {
        let trimmed = line.trim();
        let target = if trimmed.starts_with("topResumedActivity=") {
            Some(&mut top)
        } else if trimmed.starts_with("mResumedActivity:") {
            Some(&mut resumed)
        } else if trimmed.starts_with("mCurrentFocus=") {
            Some(&mut current_focus)
        } else if trimmed.starts_with("mFocusedApp=") {
            Some(&mut focused_app)
        } else {
            None
        };
        if let Some(packages) = target {
            push_unique(packages, package_from_line(trimmed));
        }
    }

    let mut out = Vec::new();
    for packages in [top, resumed, current_focus, focused_app] {
        for package in packages {
            push_unique(&mut out, package);
        }
    }

    if out.is_empty() {
        let top_dump = run_out("dumpsys", &["activity", "top"]);
        for line in top_dump.lines() {
            if let Some(rest) = line.trim().strip_prefix("ACTIVITY ") {
                push_unique(&mut out, extract_package(rest));
            }
        }
    }
    out
}

fn window_package(line: &str) -> String {
    let candidate = line.split_once("Window{").map(|(_, rest)| rest).unwrap_or(line);
    candidate
        .split_whitespace()
        .find(|token| token.contains('/'))
        .map(|token| extract_package(token.trim_end_matches('}')))
        .unwrap_or_default()
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct WindowBounds {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct VisibleWindow {
    package: String,
    bounds: Option<WindowBounds>,
}

fn parse_window_bounds(block: &str) -> Option<WindowBounds> {
    let frame = block.split_once("mFrame=")?.1.lines().next()?;
    let numbers: Vec<i32> = frame
        .split(|character: char| !character.is_ascii_digit() && character != '-')
        .filter(|part| !part.is_empty() && *part != "-")
        .filter_map(|part| part.parse().ok())
        .take(4)
        .collect();
    if numbers.len() != 4 {
        return None;
    }
    Some(WindowBounds {
        left: numbers[0],
        top: numbers[1],
        right: numbers[2],
        bottom: numbers[3],
    })
}

fn visible_window_block(block: &str) -> bool {
    let application = block.contains("ty=APPLICATION")
        || block.contains("ty=BASE_APPLICATION")
        || block.contains("type=APPLICATION");
    let policy_visible = block.contains("mPolicyVisibility=true")
        || block.contains("mPolicyVisibilityAfterAnim=true")
        || block.contains("mVisible=true");
    let visible = (block.contains("isOnScreen=true")
        && block.contains("mHasSurface=true")
        && policy_visible)
        || (block.contains("mVisible=true") && block.contains("mHasSurface=true"));
    let hidden = block.contains("isOnScreen=false")
        || block.contains("mPolicyVisibility=false")
        || block.contains("mHidden=true");
    application && visible && !hidden
}

fn parse_visible_windows(dump: &str) -> Vec<VisibleWindow> {
    let mut out = Vec::new();
    let mut block = String::new();
    let mut package = String::new();

    let flush = |block: &str, package: &str, out: &mut Vec<VisibleWindow>| {
        if !package.is_empty() && visible_window_block(block) {
            if !out.iter().any(|window| window.package == package) {
                out.push(VisibleWindow {
                    package: package.to_string(),
                    bounds: parse_window_bounds(block),
                });
            }
        }
    };

    for line in dump.lines() {
        let trimmed = line.trim_start();
        let starts_window = trimmed.starts_with("Window #")
            || (trimmed.starts_with("Window{") && !block.is_empty());
        if starts_window {
            flush(&block, &package, &mut out);
            block.clear();
            package.clear();
        }
        if line.contains("Window{") && package.is_empty() {
            package = window_package(line);
        }
        block.push_str(line);
        block.push('\n');
    }
    flush(&block, &package, &mut out);
    out
}

fn visible_packages_with_focus(dump: &str, focused_package: &str) -> Vec<String> {
    let windows = parse_visible_windows(dump);
    let Some(focused) = windows
        .iter()
        .find(|window| window.package == focused_package)
    else {
        return windows.into_iter().map(|window| window.package).collect();
    };

    let bounds: Vec<&WindowBounds> = windows
        .iter()
        .filter_map(|window| window.bounds.as_ref())
        .collect();
    let Some(focused_bounds) = focused.bounds.as_ref() else {
        return windows.into_iter().map(|window| window.package).collect();
    };
    let Some((min_left, min_top, max_right, max_bottom)) = bounds.iter().fold(
        None,
        |acc: Option<(i32, i32, i32, i32)>, bounds| {
            Some(match acc {
                Some((left, top, right, bottom)) => (
                    left.min(bounds.left),
                    top.min(bounds.top),
                    right.max(bounds.right),
                    bottom.max(bounds.bottom),
                ),
                None => (bounds.left, bounds.top, bounds.right, bounds.bottom),
            })
        },
    ) else {
        return windows.into_iter().map(|window| window.package).collect();
    };

    let focused_is_fullscreen = focused_bounds.left <= min_left
        && focused_bounds.top <= min_top
        && focused_bounds.right >= max_right
        && focused_bounds.bottom >= max_bottom;
    if focused_is_fullscreen {
        vec![focused_package.to_string()]
    } else {
        windows.into_iter().map(|window| window.package).collect()
    }
}

fn parse_visible_window_packages(dump: &str) -> Vec<String> {
    parse_visible_windows(dump)
        .into_iter()
        .map(|window| window.package)
        .collect()
}

fn select_visible_game(
    focused: &[String],
    visible: &[String],
    profiles: &[Profile],
) -> Option<Profile> {
    let has_visible_windows = !visible.is_empty();
    for package in focused {
        if !has_visible_windows || visible.iter().any(|item| item == package) {
            if let Some(profile) = profiles.iter().find(|profile| &profile.package == package) {
                return Some(profile.clone());
            }
        }
    }
    for package in visible {
        if let Some(profile) = profiles.iter().find(|profile| &profile.package == package) {
            return Some(profile.clone());
        }
    }
    None
}

fn scan_visible_packages() -> (Vec<String>, Vec<String>) {
    let activity = run_out("dumpsys", &["activity", "activities"]);
    let windows = run_out("dumpsys", &["window", "windows"]);
    let focused = parse_focused_packages(&activity);
    let visible = focused
        .first()
        .map(|package| visible_packages_with_focus(&windows, package))
        .unwrap_or_else(|| parse_visible_window_packages(&windows));
    log(
        "INFO",
        &format!(
            "app scan: focused=[{}] visible=[{}] source=activity+window (recents ignored)",
            focused.join(", "),
            visible.join(", ")
        ),
    );
    (focused, visible)
}

fn screen_off_or_locked() -> bool {
    let power = run_out("dumpsys", &["power"]).to_ascii_lowercase();
    let policy = run_out("dumpsys", &["window", "policy"]).to_ascii_lowercase();
    power.contains("mwakefulness=asleep")
        || power.contains("mwakefulness=dozing")
        || power.contains("display power: state=off")
        || power.contains("mscreenon=false")
        || policy.contains("mshowinglockscreen=true")
        || policy.contains("mdreaminglockscreen=true")
}

/// AppConfigs.txt lines: `package:hal:policy:zone:agghal`
fn find_app_config(package: &str) -> Option<(String, String, String, String)> {
    let text = fs::read_to_string(APP_CONFIGS).unwrap_or_default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split(':').collect();
        if parts.len() >= 5 && parts[0].trim() == package {
            let cfg = (
                parts[1].trim().to_string(),
                parts[2].trim().to_string(),
                parts[3].trim().to_string(),
                parts[4].trim().to_string(),
            );
            log(
                "INFO",
                &format!(
                    "app config: exact match for '{}' (hal='{}' policy='{}' zone='{}' agghal='{}')",
                    package, cfg.0, cfg.1, cfg.2, cfg.3
                ),
            );
            return Some(cfg);
        }
    }
    None
}

fn is_porn(package: &str) -> bool {
    let text = fs::read_to_string(PORN_CATEGORIES).unwrap_or_default();
    for line in text.lines() {
        if line.trim() == package {
            log("INFO", &format!("app filter: '{}' matches PornCategories", package));
            return true;
        }
    }
    false
}

fn profile_for_package(package: &str, global: &Profile) -> Option<Profile> {
    let Some(config) = find_app_config(package) else {
        if !is_porn(package) {
            return None;
        }
        return Some(Profile::new(
            package,
            &global.hal,
            &global.policy,
            &global.zone,
            &global.agghal,
        ));
    };

    Some(Profile::new(
        package,
        if config.0.is_empty() { &global.hal } else { &config.0 },
        if config.1.is_empty() { &global.policy } else { &config.1 },
        if config.2.is_empty() { &global.zone } else { &config.2 },
        if config.3.is_empty() { &global.agghal } else { &config.3 },
    ))
}

fn select_visible_profile(
    focused: &[String],
    visible: &[String],
    global: &Profile,
) -> Option<Profile> {
    let mut packages = Vec::new();
    for package in focused.iter().chain(visible.iter()) {
        push_unique(&mut packages, package.clone());
    }
    let profiles: Vec<Profile> = packages
        .iter()
        .filter_map(|package| profile_for_package(package, global))
        .collect();
    select_visible_game(focused, visible, &profiles)
}

fn grace_seconds() -> u64 {
    conf_get("GRACE_SECONDS")
        .parse::<u64>()
        .ok()
        .filter(|seconds| *seconds > 0)
        .unwrap_or(DEFAULT_GRACE_SECONDS)
}

fn strip_bracket_prefix(rest: &str) -> String {
    let rest = rest.trim();
    if rest.starts_with('[') {
        if let Some(idx) = rest.find(']') {
            return rest[idx + 1..].trim_start_matches([' ', '\t']).to_string();
        }
    }
    rest.to_string()
}

fn update_description() {
    let state = read_trim(STATE_FILE);
    let target = match state.as_str() {
        "Horny" => "[ ✨ Running ] ",
        "NotHorny" => "[ 😴 Balance Mode ] ",
        _ => "[ ❌ Not Working ] ",
    };

    let Ok(text) = fs::read_to_string(MODULE_PROP) else {
        log("ERROR", "description: cannot read module.prop");
        return;
    };
    let mut changed = false;
    let mut lines: Vec<String> = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("description=") {
            let cleaned = strip_bracket_prefix(rest);
            let new_line = format!("description={}{}", target, cleaned);
            if new_line != line {
                log(
                    "INFO",
                    &format!("description: '{}' -> '{}'", line, new_line),
                );
                changed = true;
                lines.push(new_line);
            } else {
                lines.push(line.to_string());
            }
        } else {
            lines.push(line.to_string());
        }
    }
    if changed {
        write_file(MODULE_PROP, lines.join("\n"));
    } else {
        log("INFO", "description: already up to date, no change");
    }
}

#[cfg(test)]
mod tests {
    use super::{
        parse_focused_packages, parse_visible_window_packages, select_visible_game,
        visible_packages_with_focus, Profile,
    };

    #[test]
    fn focused_parser_prioritizes_top_resumed_and_ignores_system_tokens() {
        let dump = r#"
            mCurrentFocus=Window{4b2 u0 com.whatsapp/.MainActivity}
            topResumedActivity=ActivityRecord{abc u0 com.game.beta/.MainActivity t12}
        "#;

        assert_eq!(
            parse_focused_packages(dump),
            vec!["com.game.beta".to_string(), "com.whatsapp".to_string()]
        );
    }

    #[test]
    fn focused_parser_extracts_current_focus_window_when_top_activity_is_missing() {
        let dump = r#"
            mCurrentFocus=Window{4b2 u0 com.whatsapp/.MainActivity}
            mFocusedApp=ActivityRecord{abc u0 com.game.alpha/.MainActivity t12}
        "#;

        assert_eq!(
            parse_focused_packages(dump),
            vec!["com.whatsapp".to_string(), "com.game.alpha".to_string()]
        );
    }

    #[test]
    fn visible_window_parser_keeps_application_window_and_drops_hidden_window() {
        let dump = r#"
Window #1 Window{1 u0 com.game.alpha/com.game.alpha.Main}
  mAttrs=WM.LayoutParams{... ty=BASE_APPLICATION}
  mHasSurface=true isReadyForDisplay=true
  isOnScreen=true mPolicyVisibility=true
Window #2 Window{2 u0 com.game.hidden/com.game.hidden.Main}
  mAttrs=WM.LayoutParams{... ty=APPLICATION}
  mHasSurface=true isReadyForDisplay=true
  isOnScreen=false mPolicyVisibility=false
        "#;

        assert_eq!(
            parse_visible_window_packages(dump),
            vec!["com.game.alpha".to_string()]
        );
    }

    #[test]
    fn visible_window_parser_accepts_policy_visibility_after_animation() {
        let dump = r#"
Window #1 Window{1 u0 com.game.alpha/com.game.alpha.Main}
  mAttrs=WM.LayoutParams{... ty=APPLICATION}
  mFrame=[0,0][1080,2400]
  mHasSurface=true isOnScreen=true mPolicyVisibilityAfterAnim=true
        "#;

        assert_eq!(
            parse_visible_window_packages(dump),
            vec!["com.game.alpha".to_string()]
        );
    }

    #[test]
    fn visible_window_parser_extracts_compact_window_package() {
        let dump = r#"
Window{com.game.alpha/.Main}
  mAttrs=WM.LayoutParams{... ty=APPLICATION}
  mFrame=[0,0][1080,2400]
  mHasSurface=true isOnScreen=true mPolicyVisibility=true
        "#;

        assert_eq!(
            parse_visible_window_packages(dump),
            vec!["com.game.alpha".to_string()]
        );
    }

    #[test]
    fn nested_parent_window_does_not_split_application_window_block() {
        let dump = r#"
Window #1 Window{1 u0 com.game.alpha/.Main}
  mParentWindow=Window{parent u0 com.game.parent/.Main}
  mAttrs=WM.LayoutParams{... ty=APPLICATION}
  mFrame=[0,0][1080,2400]
  mHasSurface=true isOnScreen=true mPolicyVisibility=true
        "#;

        assert_eq!(
            parse_visible_window_packages(dump),
            vec!["com.game.alpha".to_string()]
        );
    }

    #[test]
    fn fullscreen_non_game_hides_background_game_but_floating_window_keeps_it_visible() {
        let fullscreen = r#"
Window #1 Window{1 u0 com.whatsapp/.Main}
  mAttrs=WM.LayoutParams{... ty=APPLICATION}
  mFrame=[0,0][1080,2400]
  mHasSurface=true isOnScreen=true mPolicyVisibility=true
Window #2 Window{2 u0 com.game.alpha/.Main}
  mAttrs=WM.LayoutParams{... ty=APPLICATION}
  mFrame=[0,0][1080,2400]
  mHasSurface=true isOnScreen=true mPolicyVisibility=true
        "#;
        let floating = r#"
Window #1 Window{1 u0 com.whatsapp/.Bubble}
  mAttrs=WM.LayoutParams{... ty=APPLICATION}
  mFrame=[620,120][1060,820]
  mHasSurface=true isOnScreen=true mPolicyVisibility=true
Window #2 Window{2 u0 com.game.alpha/.Main}
  mAttrs=WM.LayoutParams{... ty=APPLICATION}
  mFrame=[0,0][1080,2400]
  mHasSurface=true isOnScreen=true mPolicyVisibility=true
        "#;

        assert_eq!(
            visible_packages_with_focus(&fullscreen, "com.whatsapp"),
            vec!["com.whatsapp".to_string()]
        );
        assert_eq!(
            visible_packages_with_focus(&floating, "com.whatsapp"),
            vec!["com.whatsapp".to_string(), "com.game.alpha".to_string()]
        );
    }

    #[test]
    fn visible_game_wins_over_non_game_focus_but_focused_game_wins_over_background_game() {
        let alpha = Profile::new("com.game.alpha", "1", "stepwise", "0", "1");
        let beta = Profile::new("com.game.beta", "0", "stepwise", "1", "0");
        let configured = vec![alpha.clone(), beta.clone()];

        assert_eq!(
            select_visible_game(
                &["com.whatsapp".to_string()],
                &["com.whatsapp".to_string(), "com.game.alpha".to_string()],
                &configured,
            ),
            Some(alpha.clone())
        );
        assert_eq!(
            select_visible_game(
                &["com.game.beta".to_string(), "com.game.alpha".to_string()],
                &["com.game.beta".to_string(), "com.game.alpha".to_string()],
                &configured,
            ),
            Some(beta)
        );
    }

    #[test]
    fn profile_change_requires_restore_before_apply() {
        let alpha = Profile::new("com.game.alpha", "1", "stepwise", "0", "1");
        let same_alpha = alpha.clone();
        let beta = Profile::new("com.game.beta", "0", "stepwise", "1", "0");

        assert!(!alpha.needs_restore_before(&same_alpha));
        assert!(alpha.needs_restore_before(&beta));
    }
}

fn power_supply_patterns(names: &[&str]) -> Vec<PathBuf> {
    crate::ops::power_supply_dirs()
        .into_iter()
        .filter(|dir| names.iter().any(|name| dir.join(name).is_file()))
        .collect()
}

fn apply_and_backup(backup: &Path, target: &str, nodes: &[PathBuf]) {
    for node in nodes {
        let orig = read_raw(node).trim_end_matches(['\n', '\r']).to_string();
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(backup) {
            let _ = writeln!(f, "{}|{}", node.display(), orig);
        }
        set_mode(node, 0o666);
        echo(node, target);
    }
}

fn restore_backup() {
    let text = read_raw(CHARGE_BACKUP);
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some((node, val)) = line.split_once('|') {
            if val.is_empty() {
                continue;
            }
            let path = Path::new(node);
            set_mode(path, 0o666);
            echo(path, val);
            set_mode(path, 0o664);
        }
    }
    if fs::remove_file(CHARGE_BACKUP).is_ok() {
        log("INFO", "fast charge: backup file removed");
    }
}

fn fast_charge_on(limit_charge: &[PathBuf]) {
    log("INFO", "fast charge: enabling");
    let current = power_supply_patterns(&[
        "constant_charge_current_max",
        "input_current_limit",
        "charge_control_limit",
        "current_max",
    ]);
    let voltage = power_supply_patterns(&["input_voltage_limit", "voltage_max"]);
    let siop = power_supply_patterns(&["siop_level"]);
    let temperature = power_supply_patterns(&["temp_warm", "temp_hot"]);
    log(
        "INFO",
        &format!(
            "fast charge: nodes current={} voltage={} siop={} temperature={}",
            current.len(),
            voltage.len(),
            siop.len(),
            temperature.len()
        ),
    );
    write_file(CHARGE_BACKUP, "");
    apply_and_backup(Path::new(CHARGE_BACKUP), "5750000", &current);
    apply_and_backup(Path::new(CHARGE_BACKUP), "12500000", &voltage);
    apply_and_backup(Path::new(CHARGE_BACKUP), "100", &siop);
    apply_and_backup(Path::new(CHARGE_BACKUP), "570", &temperature);
    for node in limit_charge {
        put(node, "0");
    }
    universal::fast_charge_scan("1");
    log("SUCCESS", "fast charge: enabled");
}

fn fast_charge_off(limit_charge: &[PathBuf]) {
    log("INFO", "fast charge: disabling, restoring backup");
    restore_backup();
    for node in limit_charge {
        put(node, "1");
    }
    universal::fast_charge_scan("0");
    log("SUCCESS", "fast charge: disabled");
}

fn charge_control_limit_nodes() -> Vec<PathBuf> {
    let mut out = Vec::new();
    collect_files("/sys/devices", &|p: &Path| {
        p.file_name().map(|n| n == "charge_control_limit").unwrap_or(false)
    }, &mut out);
    out
}

pub fn run_daemon() {
    set_tag("service");
    let mypid = std::process::id().to_string();

    if is_file(PIDFILE) {
        let old = read_trim(PIDFILE);
        if !old.is_empty() && old != mypid && is_alive(&old) {
            log("INFO", &format!("daemon: killing old instance (PID {})", old));
            run("kill", &["-9", &old]);
        }
    }
    write_file(PIDFILE, format!("{}\n", mypid));

    while run_out("getprop", &["sys.boot_completed"]).trim().is_empty() {
        log("INFO", "daemon: waiting for boot completion");
        sleep(7);
    }
    log("SUCCESS", "Boot completed detected");

    let mut mode = {
        let m = conf_get("MODE");
        if m.is_empty() {
            log("INFO", "daemon: MODE not set in thermal.conf, default 'auto'");
            "auto".to_string()
        } else {
            m
        }
    };
    let hal = conf_get("HAL");
    let mut charge = conf_get("Charge");
    log(
        "INFO",
        &format!(
            "daemon: initial config MODE='{}' HAL='{}' Charge='{}'",
            mode, hal, charge
        ),
    );

    for path in [
        "/data/vendor/thermal/config",
        "/data/vendor/thermal/thermal.dump",
        "/data/vendor/thermal/thermal_history.dump",
    ] {
        if fs::remove_file(path).is_ok() {
            log("INFO", &format!("daemon: removed {}", path));
        }
    }

    log("INFO", &format!("daemon: started (PID {})", mypid));
    write_file(STATE_FILE, "NotHorny\n");

    universal::block_queue();

    let global_policy = read_trim(ZPOLICY);
    if !global_policy.is_empty() {
        log("INFO", &format!("daemon: zpolicy='{}', applying", global_policy));
        universal::zone_policy(&global_policy);
    } else {
        log("INFO", "daemon: zpolicy empty, skip");
    }

    if conf_get("DISABLE_PANIC") == "1" {
        log("INFO", "daemon: DISABLE_PANIC=1, running panic scan");
        universal::panic_scan();
    } else {
        log("INFO", "daemon: DISABLE_PANIC != 1, skip panic scan");
    }

    let limit_charge = charge_control_limit_nodes();
    log(
        "INFO",
        &format!(
            "daemon: {} charge_control_limit node(s) found",
            limit_charge.len()
        ),
    );

    let caps = chip::detect();
    log("INFO", &format!("daemon: using chip {}", caps.describe()));

    log("INFO", "daemon: initial sleep 10");
    sleep(10);

    let mut thermal_disabled = false;
    let mut current_profile: Option<Profile> = None;
    let mut grace_until: Option<Instant> = None;
    let mut fallback_mounted = false;
    let mut thermal_guard_baseline: Option<Vec<(String, String)>> = None;

    set_tag("service");
    loop {
        log(
            "INFO",
            &format!("--- loop iteration (state={} mode={}) ---", read_trim(STATE_FILE), mode),
        );

        mode = {
            let m = conf_get("MODE");
            if m.is_empty() { "auto".to_string() } else { m }
        };
        let hal = conf_get("HAL");
        charge = conf_get("Charge");
        if charge.is_empty() {
            charge = "0".to_string();
        }
        let global_policy = read_trim(ZPOLICY);
        let global_zone = conf_get("ZONE");
        let global_agghal = conf_get("AggHal");
        let use_hal = hal.clone();
        let use_policy = global_policy.clone();
        let use_zone = if global_zone.is_empty() { "1".to_string() } else { global_zone };
        let use_agghal = if global_agghal.is_empty() { "0".to_string() } else { global_agghal };
        log(
            "INFO",
            &format!(
                "config: MODE='{}' HAL='{}' Charge='{}' policy='{}' zone='{}' agghal='{}'",
                mode, use_hal, charge, use_policy, use_zone, use_agghal
            ),
        );

        let battery_status = read_trim("/sys/class/power_supply/battery/status");
        log("INFO", &format!("battery status: '{}'", battery_status));

        let global_profile = Profile::new("GLOBAL", &use_hal, &use_policy, &use_zone, &use_agghal);
        let mut target_profile = if mode == "auto" {
            let (focused, visible) = scan_visible_packages();
            select_visible_profile(&focused, &visible, &global_profile)
        } else {
            log("INFO", "mode=static: target=Horny (STATIC)");
            Some(Profile::new(
                "STATIC",
                &global_profile.hal,
                &global_profile.policy,
                &global_profile.zone,
                &global_profile.agghal,
            ))
        };

        if mode == "auto" && target_profile.is_some() {
            grace_until = None;
        } else if mode == "auto" && thermal_disabled {
            if screen_off_or_locked() {
                log("INFO", "grace: screen is off or locked, restoring immediately");
                grace_until = None;
                target_profile = None;
            } else {
                let deadline = grace_until.get_or_insert_with(|| {
                    let deadline = Instant::now() + Duration::from_secs(grace_seconds());
                    log(
                        "INFO",
                        &format!(
                            "grace: keeping '{}' for {} seconds",
                            current_profile
                                .as_ref()
                                .map(|profile| profile.package.as_str())
                                .unwrap_or("unknown"),
                            grace_seconds()
                        ),
                    );
                    deadline
                });
                if Instant::now() < *deadline {
                    target_profile = current_profile.clone();
                } else {
                    log("INFO", "grace: expired, restoring normal mode");
                    grace_until = None;
                    target_profile = None;
                }
            }
        }

        let target_horny = target_profile.is_some();
        if !target_horny {
            log("INFO", "app scan: no visible configured/listed app active, target=NotHorny");
        }
        let active_package = target_profile
            .as_ref()
            .map(|profile| profile.package.clone())
            .unwrap_or_default();

        log(
            "INFO",
            &format!(
                "decision: target_horny={} active_package='{}' hal='{}' policy='{}' zone='{}' agghal='{}'",
                target_horny,
                active_package,
                target_profile.as_ref().map(|profile| profile.hal.as_str()).unwrap_or(&use_hal),
                target_profile.as_ref().map(|profile| profile.policy.as_str()).unwrap_or(&use_policy),
                target_profile.as_ref().map(|profile| profile.zone.as_str()).unwrap_or(&use_zone),
                target_profile.as_ref().map(|profile| profile.agghal.as_str()).unwrap_or(&use_agghal)
            ),
        );

        if mode == "auto" {
            let charging = charge == "1" && battery_status == "Charging";
            static FAST_CHARGE_STATE: std::sync::atomic::AtomicBool =
                std::sync::atomic::AtomicBool::new(false);
            let was_charging = FAST_CHARGE_STATE.load(std::sync::atomic::Ordering::Relaxed);
            if charging && !was_charging {
                fast_charge_on(&limit_charge);
                notify(
                    "Fast Charge",
                    "⚡ Fast Charge Enabled: turn off temp for better current",
                );
                log("SUCCESS", "Fast Charge Enabled");
                FAST_CHARGE_STATE.store(true, std::sync::atomic::Ordering::Relaxed);
            } else if !charging && was_charging {
                fast_charge_off(&limit_charge);
                notify(
                    "Fast Charge",
                    "🔋 Fast Charge Disabled: Restoring normal thermal state.",
                );
                log("SUCCESS", "Fast Charge Disabled");
                FAST_CHARGE_STATE.store(false, std::sync::atomic::Ordering::Relaxed);
            }
        }

        let profile_changed = match (&current_profile, &target_profile) {
            (Some(current), Some(next)) => current.needs_restore_before(next),
            (None, None) => false,
            _ => true,
        };

        if profile_changed && thermal_disabled {
            log("INFO", "transition: restoring current profile before changing target");
            write_file(STATE_FILE, "NotHorny");
            balance::run(&caps);
            set_tag("service");
            thermal_disabled = false;
            current_profile = None;
            let _ = fs::remove_file(HAL_STATE);
            let _ = fs::remove_file(AGGHAL_STATE);
            fallback_mounted = false;
            thermal_guard_baseline = None;
        }

        if target_horny && profile_changed {
            let profile = target_profile
                .as_ref()
                .expect("target_horny implies a target profile");
            log(
                "INFO",
                &format!(
                    "transition: applying '{}' hal={} policy={} zone={} agghal={}",
                    profile.package, profile.hal, profile.policy, profile.zone, profile.agghal
                ),
            );
            write_file(STATE_FILE, "Horny");
            universal::zone_policy(&profile.policy);
            write_file(HAL_STATE, format!("{}\n", profile.hal));
            write_file(AGGHAL_STATE, format!("{}\n", profile.agghal));
            if profile.hal == "1" {
                aggressive::run(&caps, &profile.policy, &profile.zone);
                set_tag("service");
                notify("Thermal", &format!("🚀 Aggressive mode Apply for {}", profile.package));
                log("SUCCESS", &format!("Aggressive mode applied for {}", profile.package));
            } else {
                amature::run(&caps, &profile.policy, &profile.zone);
                set_tag("service");
                notify("Thermal", &format!("🤡 Amature mode Apply for {}", profile.package));
                log("SUCCESS", &format!("Amature mode applied for {}", profile.package));
            }
            thermal_disabled = true;
            current_profile = Some(profile.clone());
            thermal_guard_baseline = if profile.hal == "1" && profile.agghal == "1" {
                Some(universal::thermal_guard_snapshot())
            } else {
                None
            };
        }

        if !target_horny && thermal_disabled {
            log("INFO", "transition: applying normal mode");
            write_file(STATE_FILE, "NotHorny");
            balance::run(&caps);
            set_tag("service");
            notify("Thermal", "😴 Normal mode Apply");
            log("SUCCESS", "Normal mode applied");
            thermal_disabled = false;
            current_profile = None;
            let _ = fs::remove_file(HAL_STATE);
            let _ = fs::remove_file(AGGHAL_STATE);
            fallback_mounted = false;
            thermal_guard_baseline = None;
        }

        update_description();
        log("INFO", "sleep 5 with thermal watchdog");
        for _ in 0..5 {
            sleep(1);
            if thermal_disabled
                && current_profile
                    .as_ref()
                    .map(|profile| profile.hal == "1" && profile.agghal == "1")
                    .unwrap_or(false)
                && thermal_guard_baseline
                    .as_mut()
                    .map(|baseline| universal::thermal_guard_watchdog(baseline))
                    .unwrap_or(false)
                && !fallback_mounted
            {
                log(
                    "WARNING",
                    "thermal guard: HAL restarted during watchdog window; enabling mount fallback",
                );
                universal::hal_bind();
                fallback_mounted = universal::hal_fallback_active();
            }
        }
    }
}

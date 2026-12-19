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
const AGGHAL_STATE: &str = "/data/adb/modules/LickingT/CurrentAggHalState";
const DEFAULT_GRACE_SECONDS: u64 = 30;
const MAX_STARTUP_RESTORE_ATTEMPTS: usize = 3;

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

fn command_line_is_lickt(command_line: &str) -> bool {
    let executable = command_line.split('\0').next().unwrap_or("").trim();
    Path::new(executable)
        .file_name()
        .map(|name| name == "LickT")
        .unwrap_or(false)
}

fn startup_restore_should_retry(restored: bool, attempt: usize) -> bool {
    !restored && attempt < MAX_STARTUP_RESTORE_ATTEMPTS
}

fn is_lickt_process(pid: &str) -> bool {
    if pid.is_empty() || !pid.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    command_line_is_lickt(&read_raw(format!("/proc/{}/cmdline", pid)))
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

#[derive(Debug, Eq, PartialEq)]
enum Transition {
    None,
    Apply,
    SwitchProfile,
    RestoreToNormal,
}

#[derive(Debug, Eq, PartialEq)]
enum FastChargeTransition {
    None,
    Enable,
    Disable,
}

fn fast_charge_transition(
    mode: &str,
    charging: bool,
    active: bool,
    recovery_pending: bool,
) -> FastChargeTransition {
    if recovery_pending {
        return FastChargeTransition::Disable;
    }
    if mode != "auto" {
        return if active {
            FastChargeTransition::Disable
        } else {
            FastChargeTransition::None
        };
    }
    match (charging, active) {
        (true, false) => FastChargeTransition::Enable,
        (false, true) => FastChargeTransition::Disable,
        _ => FastChargeTransition::None,
    }
}

fn transition_kind(
    current: Option<&Profile>,
    target: Option<&Profile>,
    thermal_disabled: bool,
) -> Transition {
    match (current, target, thermal_disabled) {
        (Some(_), None, true) => Transition::RestoreToNormal,
        (Some(current), Some(next), true) if current != next => Transition::SwitchProfile,
        (_, Some(_), false) | (None, Some(_), true) => Transition::Apply,
        _ => Transition::None,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        fast_charge_transition, parse_focused_packages, parse_visible_window_packages,
        command_line_is_lickt, select_visible_game, transition_kind, visible_packages_with_focus,
        startup_restore_should_retry, FastChargeTransition, Profile, Transition,
        MAX_STARTUP_RESTORE_ATTEMPTS,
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
    fn changed_profile_is_not_treated_as_unchanged() {
        let alpha = Profile::new("com.game.alpha", "1", "stepwise", "0", "1");
        let beta = Profile::new("com.game.beta", "0", "stepwise", "1", "0");

        assert_eq!(transition_kind(Some(&alpha), Some(&alpha), true), Transition::None);
        assert_eq!(
            transition_kind(Some(&alpha), Some(&beta), true),
            Transition::SwitchProfile
        );
    }

    #[test]
    fn game_exit_is_classified_as_restore_to_normal() {
        let alpha = Profile::new("com.game.alpha", "1", "stepwise", "0", "1");

        assert_eq!(
            transition_kind(Some(&alpha), None, true),
            Transition::RestoreToNormal
        );
    }

    #[test]
    fn changed_game_profile_is_classified_as_switch_profile() {
        let alpha = Profile::new("com.game.alpha", "1", "stepwise", "0", "1");
        let beta = Profile::new("com.game.beta", "0", "stepwise", "1", "0");

        assert_eq!(
            transition_kind(Some(&alpha), Some(&beta), true),
            Transition::SwitchProfile
        );
    }

    #[test]
    fn unchanged_normal_state_has_no_transition() {
        assert_eq!(transition_kind(None, None, false), Transition::None);
    }

    #[test]
    fn static_mode_disables_fast_charge_left_active_by_auto_mode() {
        assert_eq!(
            fast_charge_transition("static", true, true, false),
            FastChargeTransition::Disable
        );
    }

    #[test]
    fn active_fast_charge_backup_does_not_trigger_restore_in_auto_mode() {
        assert_eq!(
            fast_charge_transition("auto", true, true, false),
            FastChargeTransition::None
        );
    }

    #[test]
    fn failed_restore_requests_retry_even_while_charging() {
        assert_eq!(
            fast_charge_transition("auto", true, true, true),
            FastChargeTransition::Disable
        );
    }

    #[test]
    fn pid_identity_accepts_only_lickt_command_lines() {
        assert!(command_line_is_lickt("/system/bin/LickT\0daemon\0"));
        assert!(!command_line_is_lickt("/system/bin/surfaceflinger\0/data/LickT\0"));
        assert!(!command_line_is_lickt("/system/bin/surfaceflinger\0"));
    }

    #[test]
    fn startup_restore_stops_retrying_after_maximum_attempts() {
        assert!(startup_restore_should_retry(false, 1));
        assert!(!startup_restore_should_retry(false, MAX_STARTUP_RESTORE_ATTEMPTS));
        assert!(!startup_restore_should_retry(true, 1));
    }
}

fn power_supply_patterns(names: &[&str]) -> Vec<PathBuf> {
    let mut nodes = Vec::new();
    for dir in crate::ops::power_supply_dirs() {
        for name in names {
            let node = dir.join(name);
            if node.is_file() {
                nodes.push(node);
            }
        }
    }
    dedupe(nodes)
}

fn apply_and_backup(backup: &Path, target: &str, nodes: &[PathBuf]) -> bool {
    for node in nodes {
        let orig = match fs::read_to_string(node) {
            Ok(value) => value.trim_end_matches(['\n', '\r']).to_string(),
            Err(error) => {
                log(
                    "ERROR",
                    &format!("fast charge: cannot back up {}: {}", node.display(), error),
                );
                return false;
            }
        };
        let mut file = match OpenOptions::new().create(true).append(true).open(backup) {
            Ok(file) => file,
            Err(error) => {
                log(
                    "ERROR",
                    &format!("fast charge: cannot open backup {}: {}", backup.display(), error),
                );
                return false;
            }
        };
        if let Err(error) = writeln!(file, "{}|{}", node.display(), orig) {
            log(
                "ERROR",
                &format!("fast charge: cannot write backup {}: {}", backup.display(), error),
            );
            return false;
        }
        set_mode(node, 0o666);
        echo(node, target);
    }
    true
}

fn restore_backup() -> bool {
    let failures_before = operation_failure_count();
    let Ok(text) = fs::read_to_string(CHARGE_BACKUP) else {
        log("ERROR", "fast charge: backup file is missing, cannot restore");
        return false;
    };
    let mut restored = true;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some((node, val)) = line.split_once('|') {
            let path = Path::new(node);
            set_mode(path, 0o666);
            if let Err(error) = fs::write(path, val) {
                log(
                    "ERROR",
                    &format!("fast charge: restore {} failed: {}", path.display(), error),
                );
                restored = false;
            }
            set_mode(path, 0o664);
        }
    }
    restored = restored && operation_failure_count() == failures_before;
    if restored {
        if fs::remove_file(CHARGE_BACKUP).is_ok() {
            log("INFO", "fast charge: backup file removed");
        }
    } else {
        log("ERROR", "fast charge: backup retained for retry");
    }
    restored
}

fn fast_charge_on(limit_charge: &[PathBuf]) -> bool {
    log("INFO", "fast charge: enabling");
    let failures_before = operation_failure_count();
    let current = power_supply_patterns(&[
        "constant_charge_current_max",
        "input_current_limit",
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
    if let Err(error) = fs::write(CHARGE_BACKUP, []) {
        log(
            "ERROR",
            &format!("fast charge: cannot create backup {}: {}", CHARGE_BACKUP, error),
        );
        return false;
    }
    let backed_up = apply_and_backup(Path::new(CHARGE_BACKUP), "5750000", &current)
        && apply_and_backup(Path::new(CHARGE_BACKUP), "12500000", &voltage)
        && apply_and_backup(Path::new(CHARGE_BACKUP), "100", &siop)
        && apply_and_backup(Path::new(CHARGE_BACKUP), "570", &temperature)
        && apply_and_backup(Path::new(CHARGE_BACKUP), "0", limit_charge)
        && operation_failure_count() == failures_before;
    if !backed_up {
        log("ERROR", "fast charge: backup failed, restoring partial changes");
        let _ = restore_backup();
        return false;
    }
    if !universal::fast_charge_scan("1") {
        log("ERROR", "fast charge: scanner enable failed, restoring partial changes");
        let _ = universal::fast_charge_scan("0");
        let _ = restore_backup();
        return false;
    }
    log("SUCCESS", "fast charge: enabled");
    true
}

fn fast_charge_off() -> bool {
    log("INFO", "fast charge: disabling, restoring backup");
    if !universal::fast_charge_scan("0") {
        log("ERROR", "fast charge: scanner disable failed, keeping backup for retry");
        return false;
    }
    if !restore_backup() {
        log("ERROR", "fast charge: restore incomplete, keeping fast charge nodes unchanged");
        return false;
    }
    log("SUCCESS", "fast charge: disabled");
    true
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
            if is_lickt_process(&old) {
                log("INFO", &format!("daemon: killing old instance (PID {})", old));
                run("kill", &["-9", &old]);
            } else {
                log(
                    "WARNING",
                    &format!("daemon: stale PID {} belongs to another process, not killing", old),
                );
            }
        }
    }
    write_file(PIDFILE, format!("{}\n", mypid));

    while run_out("getprop", &["sys.boot_completed"]).trim() != "1" {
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

    log("INFO", "daemon: restoring thermal state before monitoring apps");
    let mut startup_restored = false;
    for attempt in 1..=MAX_STARTUP_RESTORE_ATTEMPTS {
        let restored = balance::run(&caps);
        if restored {
            startup_restored = true;
            break;
        }
        log(
            "ERROR",
            &format!(
                "daemon: startup thermal restore failed (attempt {}/{})",
                attempt, MAX_STARTUP_RESTORE_ATTEMPTS
            ),
        );
        if startup_restore_should_retry(restored, attempt) {
            set_tag("service");
            sleep(5);
        }
    }
    if !startup_restored {
        log(
            "WARNING",
            "daemon: startup restore did not fully succeed; continuing to monitoring",
        );
    }
    write_file(STATE_FILE, "NotHorny\n");
    update_description();
    set_tag("service");

    log("INFO", "daemon: initial sleep 10");
    sleep(10);

    let mut thermal_disabled = false;
    let mut current_profile: Option<Profile> = None;
    let mut grace_until: Option<Instant> = None;
    static FAST_CHARGE_STATE: std::sync::atomic::AtomicBool =
        std::sync::atomic::AtomicBool::new(false);
    static FAST_CHARGE_RECOVERY: std::sync::atomic::AtomicBool =
        std::sync::atomic::AtomicBool::new(false);

    if is_file(CHARGE_BACKUP) {
        log("WARNING", "daemon: found fast charge backup from a previous run, restoring it");
        if fast_charge_off() {
            FAST_CHARGE_STATE.store(false, std::sync::atomic::Ordering::Relaxed);
        } else {
            FAST_CHARGE_STATE.store(true, std::sync::atomic::Ordering::Relaxed);
            FAST_CHARGE_RECOVERY.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }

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

        let charging = charge == "1" && battery_status == "Charging";
        let was_charging = FAST_CHARGE_STATE.load(std::sync::atomic::Ordering::Relaxed);
        let recovery_pending = FAST_CHARGE_RECOVERY.load(std::sync::atomic::Ordering::Relaxed);
        match fast_charge_transition(
            &mode,
            charging,
            was_charging,
            recovery_pending,
        ) {
            FastChargeTransition::Enable => {
                if fast_charge_on(&limit_charge) {
                    notify(
                        "Fast Charge",
                        "⚡ Fast Charge Enabled: turn off temp for better current",
                    );
                    log("SUCCESS", "Fast Charge Enabled");
                    FAST_CHARGE_STATE.store(true, std::sync::atomic::Ordering::Relaxed);
                    FAST_CHARGE_RECOVERY.store(false, std::sync::atomic::Ordering::Relaxed);
                } else if is_file(CHARGE_BACKUP) {
                    FAST_CHARGE_STATE.store(true, std::sync::atomic::Ordering::Relaxed);
                    FAST_CHARGE_RECOVERY.store(true, std::sync::atomic::Ordering::Relaxed);
                } else {
                    FAST_CHARGE_STATE.store(false, std::sync::atomic::Ordering::Relaxed);
                }
            }
            FastChargeTransition::Disable => {
                if fast_charge_off() {
                    notify(
                        "Fast Charge",
                        "🔋 Fast Charge Disabled: Restoring normal thermal state.",
                    );
                    log("SUCCESS", "Fast Charge Disabled");
                    FAST_CHARGE_STATE.store(false, std::sync::atomic::Ordering::Relaxed);
                    FAST_CHARGE_RECOVERY.store(false, std::sync::atomic::Ordering::Relaxed);
                } else {
                    FAST_CHARGE_RECOVERY.store(true, std::sync::atomic::Ordering::Relaxed);
                }
            }
            FastChargeTransition::None => {}
        }

        let transition = transition_kind(
            current_profile.as_ref(),
            target_profile.as_ref(),
            thermal_disabled,
        );

        if matches!(transition, Transition::RestoreToNormal | Transition::SwitchProfile) {
            log("INFO", "transition: restoring current profile before changing target");
            if !balance::run(&caps) {
                log("ERROR", "transition: restore failed, retrying before applying target");
                set_tag("service");
                sleep(5);
                continue;
            }
            write_file(STATE_FILE, "NotHorny");
            update_description();
            set_tag("service");
            if transition == Transition::RestoreToNormal {
                notify("Thermal", "😴 Normal mode Apply");
            }
            thermal_disabled = false;
            current_profile = None;
            let _ = fs::remove_file(AGGHAL_STATE);
        }

        if target_horny && matches!(transition, Transition::Apply | Transition::SwitchProfile) {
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
            update_description();
            universal::zone_policy(&profile.policy);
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
        }

        update_description();
        log("INFO", "sleep 5");
        sleep(5);
    }
}

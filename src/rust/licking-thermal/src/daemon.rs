use std::fs;
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use crate::balance;
use crate::charge::{self, Charge};
use crate::chip;
use crate::recovery::{invalid, Entry, Kind, Store};
use crate::universal;
use crate::util::*;

const CONF: &str = "/data/adb/modules/LickingT/thermal.conf";
const ZPOLICY: &str = "/data/adb/modules/LickingT/zpolicy";
const STATE_FILE: &str = "/data/adb/modules/LickingT/CurrentState";
const APP_CONFIGS: &str = "/data/adb/modules/LickingT/AppConfigs.txt";
const PORN_CATEGORIES: &str = "/data/adb/modules/LickingT/PornArchive/PornCategories.txt";
const MODULE_PROP: &str = "/data/adb/modules/LickingT/module.prop";
const PIDFILE: &str = "/data/adb/modules/LickingT/daemon.pid";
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
    fn plan(&self, store: &crate::recovery::Store) -> Vec<crate::recovery::Entry> {
        crate::ops::plan_nodes(
            &store.baseline,
            self.hal == "1",
            self.zone != "0",
            &self.policy,
        )
    }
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
    let candidate = line
        .split_once("Window{")
        .map(|(_, rest)| rest)
        .unwrap_or(line);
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
    let visible =
        (block.contains("isOnScreen=true") && block.contains("mHasSurface=true") && policy_visible)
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
        if !package.is_empty()
            && visible_window_block(block)
            && !out.iter().any(|window| window.package == package)
        {
            out.push(VisibleWindow {
                package: package.to_string(),
                bounds: parse_window_bounds(block),
            });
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
    let Some((min_left, min_top, max_right, max_bottom)) =
        bounds
            .iter()
            .fold(None, |acc: Option<(i32, i32, i32, i32)>, bounds| {
                Some(match acc {
                    Some((left, top, right, bottom)) => (
                        left.min(bounds.left),
                        top.min(bounds.top),
                        right.max(bounds.right),
                        bottom.max(bounds.bottom),
                    ),
                    None => (bounds.left, bounds.top, bounds.right, bounds.bottom),
                })
            })
    else {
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
            return Some((
                parts[1].trim().to_string(),
                parts[2].trim().to_string(),
                parts[3].trim().to_string(),
                parts[4].trim().to_string(),
            ));
        }
    }
    None
}

fn is_porn(package: &str) -> bool {
    let text = fs::read_to_string(PORN_CATEGORIES).unwrap_or_default();
    text.lines().any(|line| line.trim() == package)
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
        if config.0.is_empty() {
            &global.hal
        } else {
            &config.0
        },
        if config.1.is_empty() {
            &global.policy
        } else {
            &config.1
        },
        if config.2.is_empty() {
            &global.zone
        } else {
            &config.2
        },
        if config.3.is_empty() {
            &global.agghal
        } else {
            &config.3
        },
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
        "RestoreFailed" => "[ Restore failed ] ",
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
        command_line_is_lickt, fast_charge_transition, parse_focused_packages,
        parse_visible_window_packages, select_visible_game, startup_restore_should_retry,
        transition_kind, visible_packages_with_focus, FastChargeTransition, Profile, Transition,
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
            visible_packages_with_focus(fullscreen, "com.whatsapp"),
            vec!["com.whatsapp".to_string()]
        );
        assert_eq!(
            visible_packages_with_focus(floating, "com.whatsapp"),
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

        assert_eq!(
            transition_kind(Some(&alpha), Some(&alpha), true),
            Transition::None
        );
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
        assert!(!command_line_is_lickt(
            "/system/bin/surfaceflinger\0/data/LickT\0"
        ));
        assert!(!command_line_is_lickt("/system/bin/surfaceflinger\0"));
    }

    #[test]
    fn startup_restore_stops_retrying_after_maximum_attempts() {
        assert!(startup_restore_should_retry(false, 1));
        assert!(!startup_restore_should_retry(
            false,
            MAX_STARTUP_RESTORE_ATTEMPTS
        ));
        assert!(!startup_restore_should_retry(true, 1));
    }
}

#[cfg(test)]
mod recovery_tests {
    use super::*;
    #[test]
    fn interrupted_balance_resumes_queue_and_vendor() {
        use crate::recovery::{tests::sample, Op};
        let dir = crate::recovery::tests::dir("restart");
        let mut store = Store::open(&dir, "id", "one", true).unwrap();
        store.initialize(|| vec![sample()]).unwrap();
        store.supplement(Vec::new).unwrap();
        store.publish("boot", b"one").unwrap();
        store
            .save(
                Kind::Queue,
                &[Entry::new(
                    Op::Node,
                    "/sys/devices/block/sda/queue/iostats",
                    "1",
                    0o644,
                    "0",
                )],
            )
            .unwrap();
        store
            .persistent()
            .unwrap()
            .save(
                Kind::Vendor,
                &[Entry::new(Op::Vendor, "config", "1:2", 0, "hidden")],
            )
            .unwrap();
        let mut r = Recovery::new(store);
        assert!(r.ready());
        r.return_to_balance();
        r.io_queue.restore(&r.store, |_| false);
        drop(r);
        let r = Recovery::new(Store::open(&dir, "id", "one", true).unwrap());
        assert_eq!(r.state(false), "RestoreFailed");
        assert_eq!(r.io_queue.job, Job::Pending);
        assert!(!r.persistent.as_ref().unwrap().ready());
    }
    #[test]
    fn game_exit_retries_latest_policy_after_journal_failure() {
        use crate::recovery::Op;
        let dir = crate::recovery::tests::dir("game-policy");
        let mut r = Recovery::new(Store::open(&dir, "id", "boot", true).unwrap());
        let plan = |_: &Store, v: &str| {
            vec![Entry::new(
                Op::Node,
                "/sys/devices/virtual/thermal/thermal_zone0/policy",
                "fair_share",
                0o644,
                v,
            )]
        };
        assert!(r.policy_with("user_space", plan, |_| true, |_| true));
        r.profile = plan(&r.store, "power_allocator");
        r.return_to_balance();
        r.queue(true, false);
        assert!(!r.policy_with("step_wise", plan, |_| -> bool { panic!() }, |_| panic!()));
        assert!(r.retry_with(
            Instant::now(),
            |s| {
                s.profile.clear();
                Job::Done
            },
            |_| panic!()
        ));
        fs::create_dir(dir.join("pending.tmp")).unwrap();
        assert!(!r.policy_with("step_wise", plan, |_| -> bool { panic!() }, |_| true));
        assert!(r.last_policy.is_empty());
        fs::remove_dir(dir.join("pending.tmp")).unwrap();
        assert!(!r.policy_with("step_wise", plan, |_| false, |_| true));
        assert!(r.last_policy.is_empty());
        assert!(r.policy_with("step_wise", plan, |_| true, |_| true));
        assert_eq!(r.last_policy, "step_wise");
    }
    #[test]
    fn boot_lifecycle() {
        let dir = crate::recovery::tests::dir("boot-once");
        let mut writes = 0;
        for pass in 0..3 {
            let mut store = Store::open(&dir, "id", "one", true).unwrap();
            store
                .initialize(|| vec![crate::recovery::tests::sample()])
                .unwrap();
            store.supplement(Vec::new).unwrap();
            let mut r = Recovery::new(store);
            if r.claim_boot().unwrap() {
                let entries = crate::ops::QUEUE
                    .iter()
                    .map(|k| {
                        Entry::new(
                            crate::recovery::Op::Node,
                            &format!("/sys/devices/platform/block/sda/queue/{k}"),
                            "1",
                            0o644,
                            "0",
                        )
                    })
                    .collect();
                assert!(r.io_queue.start(
                    &r.store,
                    entries,
                    |_| {
                        writes += 1;
                        true
                    },
                    |_| false
                ));
                assert!(r.commit_boot());
            }
            assert!(r.ready());
            assert_eq!(writes, 4);
            assert_eq!(r.io_queue.entries.len(), if pass == 2 { 0 } else { 4 });
            if pass == 1 {
                r.return_to_balance();
                assert!(!r.ready());
                r.io_queue.restore(&r.store, |_| true);
                assert!(r.ready());
            }
        }
        let next = Recovery::new(Store::open(&dir, "id", "two", true).unwrap());
        assert!(next.claim_boot().unwrap());
    }
    #[test]
    fn live_policy_and_idle() {
        use std::cell::RefCell;
        let dir = crate::recovery::tests::dir("policy");
        let mut r = Recovery::new(Store::open(&dir, "id", "boot", true).unwrap());
        let value = RefCell::new(String::from("fair_share"));
        let mut scans = 0;
        let mut reads = 0;
        for name in ["user_space", "step_wise", "step_wise", ""] {
            assert!(r.policy_with(
                name,
                |_, s| {
                    scans += 1;
                    vec![Entry::new(
                        crate::recovery::Op::Node,
                        "/sys/devices/virtual/thermal/thermal_zone0/policy",
                        &value.borrow(),
                        0o644,
                        s,
                    )]
                },
                |e| {
                    value.replace(e.applied.clone());
                    true
                },
                |e| {
                    value.replace(e.value.clone());
                    true
                }
            ));
            assert_eq!(
                *value.borrow(),
                if name.is_empty() { "fair_share" } else { name }
            );
            for _ in 0..1000 {
                assert!(r.policy_with(
                    name,
                    |_, _| {
                        reads += 1;
                        vec![]
                    },
                    |_| -> bool { panic!() },
                    |_| panic!()
                ));
            }
        }
        assert_eq!((scans, reads), (2, 0));
    }
    fn both() -> Recovery {
        let dir = crate::recovery::tests::dir("retry");
        let store = Store::open(&dir, "id", "boot", true).unwrap();
        let mut r = Recovery::new(store);
        r.thermal = Job::Pending;
        r.power = Job::Pending;
        r
    }
    #[test]
    fn unchanged_profile_retry_keeps_original_batch() {
        use std::io::Write;
        let mut r = both();
        let e = crate::recovery::tests::sample();
        r.store
            .batch(Kind::Profile, std::slice::from_ref(&e))
            .unwrap()
            .write_all(b"+")
            .unwrap();
        r.profile.push(e);
        let file = r.store.dir.join("profile");
        let batch = fs::read(&file).unwrap();
        assert_eq!(r.restore_profile(), Job::Pending);
        assert_eq!(fs::read(&file).unwrap(), batch);
    }
    #[test]
    fn migration_survives_our_failure_status() {
        let root = crate::recovery::tests::dir("migration");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("CurrentZoneState"), "0").unwrap();
        fs::write(root.join("CurrentState"), "NotHorny").unwrap();
        fs::write(
            root.join("chargebackup.txt"),
            "/sys/class/power_supply/usb/current_max|3000000\n",
        )
        .unwrap();
        let dir = root.join(".recovery");
        for boot in ["one", "one", "two"] {
            let r = Recovery::new(Store::open(&dir, "id", boot, true).unwrap());
            assert_eq!(r.check_legacy(&root).is_ok(), boot == "two");
            fs::write(root.join("CurrentState"), "RestoreFailed").unwrap();
        }
        assert!(dir.join("legacy.archive").is_file());
        assert!(!dir.join("legacy.review").exists());
    }
    #[test]
    fn bad_baseline_still_attempts_both_sessions() {
        let dir = crate::recovery::tests::dir("recover-blocked");
        let mut s = Store::open(&dir, "id", "boot", true).unwrap();
        s.initialize(|| vec![crate::recovery::tests::sample()])
            .unwrap();
        s.save(Kind::Profile, &s.baseline).unwrap();
        let mut e = Entry::new(
            crate::recovery::Op::Charge,
            "/sys/devices/test/power_supply/usb/current_max",
            "100",
            0o640,
            "5750000",
        );
        e.guard = "plug_count:3|4:5".into();
        s.save(Kind::Charge, &[e]).unwrap();
        drop(s);
        fs::write(dir.join("baseline"), "broken").unwrap();
        let mut r = Recovery::new(Store::open_for_recovery(&dir, "id", "boot", true).unwrap());
        let mut calls = (0, 0);
        assert!(!r.retry_with(
            Instant::now(),
            |_| {
                calls.0 += 1;
                Job::Done
            },
            |_| {
                calls.1 += 1;
                Job::Done
            }
        ));
        assert_eq!(calls, (1, 1));
        assert_eq!(r.state(false), "RestoreFailed");
        assert_eq!(fs::read_to_string(dir.join("baseline")).unwrap(), "broken");
    }
    #[test]
    fn failed_startup() {
        let mut r = both();
        let mut now = Instant::now();
        for delay in [5, 5, 10, 20, 40, 60, 60] {
            assert!(!r.retry_with(now, |_| Job::Pending, |_| Job::Pending));
            assert!(!r.ready());
            assert_eq!(r.state(false), "RestoreFailed");
            assert_eq!(r.next.unwrap().duration_since(now).as_secs(), delay);
            assert!(!r.retry_with(now, |_| panic!(), |_| panic!()));
            now = r.next.unwrap();
        }
    }
    #[test]
    fn independent_retry() {
        let mut r = both();
        let (mut t, mut c) = (0, 0);
        let now = Instant::now();
        for tick in 0..3 {
            r.retry_with(
                now + Duration::from_secs(tick * 5),
                |_| {
                    t += 1;
                    if t < 3 {
                        Job::Pending
                    } else {
                        Job::Done
                    }
                },
                |_| {
                    c += 1;
                    Job::Done
                },
            );
        }
        assert_eq!((t, c), (3, 1));
        assert!(r.ready());
        assert_eq!(r.state(false), "NotHorny");
        for tick in 0..100 {
            assert!(r.retry_with(
                now + Duration::from_secs(tick * 5),
                |_| panic!(),
                |_| panic!()
            ));
        }
    }
    #[test]
    fn manual_failure_still_restores_other_side() {
        let mut r = both();
        let now = Instant::now();
        assert!(!r.retry_with(now, |_| Job::Manual, |_| Job::Pending));
        assert!(!r.retry_with(now + Duration::from_secs(5), |_| panic!(), |_| Job::Done));
        assert_eq!(r.power, Job::Done);
        assert!(r.next.is_none());
        assert_eq!(r.state(true), "RestoreFailed");
    }
    #[test]
    fn cli_failure() {
        assert_ne!(super::exit_code(false), 0);
        assert_eq!(super::exit_code(true), 0);
    }
    #[test]
    fn stale_records_never_replay() {
        let dir = crate::recovery::tests::dir("stale");
        let mut store = Store::open(&dir, "id", "one", true).unwrap();
        store
            .initialize(|| vec![crate::recovery::tests::sample()])
            .unwrap();
        store.save(Kind::Profile, &store.baseline).unwrap();
        drop(store);
        let store = Store::open(&dir, "id", "two", false).unwrap();
        assert!(store.session(Kind::Profile).unwrap().is_empty());
        assert!(dir.join("profile.expired").exists());
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
enum Job {
    #[default]
    Done,
    Pending,
    Manual,
}

struct GlobalNodes {
    kind: Kind,
    job: Job,
    entries: Vec<Entry>,
    dirty: bool,
}
impl GlobalNodes {
    fn load(store: &Store, kind: Kind) -> Self {
        let mut entries = Vec::new();
        let mut job = load_session(store, kind, &mut entries);
        if kind == Kind::Queue && job == Job::Pending {
            job = Job::Done;
        }
        Self {
            kind,
            entries,
            job,
            dirty: false,
        }
    }
    fn queue(&mut self) {
        if !self.entries.is_empty() && self.job == Job::Done {
            self.job = Job::Pending;
        }
    }
    fn restore(&mut self, store: &Store, mut undo: impl FnMut(&Entry) -> bool) {
        if self.job != Job::Pending {
            return;
        }
        let before = self.entries.len();
        self.entries.retain(|e| !undo(e));
        if self.dirty || before != self.entries.len() {
            self.dirty = store.save(self.kind, &self.entries).is_err();
        }
        if !self.dirty && self.entries.is_empty() {
            self.job = Job::Done;
        }
    }
    fn start<A: Into<balance::Apply>>(
        &mut self,
        store: &Store,
        entries: Vec<Entry>,
        apply: impl FnMut(&Entry) -> A,
        undo: impl FnMut(&Entry) -> bool,
    ) -> bool {
        if self.job != Job::Done || !self.entries.is_empty() {
            return false;
        }
        if entries.is_empty() {
            return self.kind == Kind::Queue;
        }
        if !balance::run_batch(store, self.kind, &mut self.entries, entries, apply, undo) {
            self.queue();
            return self.kind == Kind::Queue && self.job == Job::Done;
        }
        true
    }
}
struct Recovery {
    io_queue: GlobalNodes,
    policy: GlobalNodes,
    last_policy: String,
    policy_retry: Option<(String, Instant)>,
    prepared: bool,
    persistent: Option<crate::persistent::Persistent>,
    store: Store,
    profile: Vec<Entry>,
    profile_dirty: bool,
    charge: Charge,
    thermal: Job,
    power: Job,
    blocked: bool,
    next: Option<Instant>,
    failures: usize,
}

fn load_session(store: &Store, kind: Kind, entries: &mut Vec<Entry>) -> Job {
    match store.session(kind) {
        Ok(data) if data.is_empty() => Job::Done,
        Ok(data) => {
            *entries = data;
            Job::Pending
        }
        Err(e) => {
            log(
                "ERROR",
                &format!("{kind:?} record requires manual review: {e}"),
            );
            Job::Manual
        }
    }
}

impl Recovery {
    fn new(store: Store) -> Self {
        let mut profile = Vec::new();
        let mut charge = Charge::default();
        let thermal = load_session(&store, Kind::Profile, &mut profile);
        let power = load_session(&store, Kind::Charge, &mut charge.pending);
        let persistent = store
            .persistent()
            .map(crate::persistent::Persistent::load)
            .ok();
        let blocked = store.baseline_blocked
            || persistent.is_none()
            || (!store.has_supplement() && persistent.as_ref().is_some_and(|p| p.has_records()));
        let mut recovery = Self {
            io_queue: GlobalNodes::load(&store, Kind::Queue),
            policy: GlobalNodes::load(&store, Kind::Policy),
            last_policy: String::new(),
            policy_retry: None,
            prepared: false,
            persistent,
            store,
            profile,
            profile_dirty: false,
            charge,
            thermal,
            power,
            blocked,
            next: None,
            failures: 0,
        };
        if recovery.io_queue.entries.is_empty()
            && !recovery
                .persistent
                .as_ref()
                .is_some_and(|p| p.has_records())
        {
            return recovery;
        }
        if fs::read_to_string(recovery.store.dir.join("boot"))
            .ok()
            .as_ref()
            != Some(&recovery.store.boot)
        {
            recovery.queue_boot_restore();
        }
        recovery
    }

    fn claim_boot(&self) -> io::Result<bool> {
        match fs::read_to_string(self.store.dir.join("boot")) {
            Ok(id) if id == self.store.boot || id == format!("restore:{}", self.store.boot) => {
                return Ok(false)
            }
            Ok(_) => (),
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(e) => return Err(e),
        }
        self.mark_restore()?;
        Ok(true)
    }
    fn mark_restore(&self) -> io::Result<()> {
        self.store
            .publish("boot", format!("restore:{}", self.store.boot).as_bytes())
    }
    fn commit_boot(&self) -> bool {
        self.store
            .publish("boot", self.store.boot.as_bytes())
            .is_ok()
    }
    fn boot_once(&mut self) -> bool {
        match self.claim_boot() {
            Ok(false) => return true,
            Err(e) => {
                log("ERROR", &format!("Boot marker unavailable: {e}"));
                self.blocked = true;
                return false;
            }
            Ok(true) => (),
        }
        let entries = crate::ops::plan_global(&self.store.baseline, None);
        self.io_queue.start(
            &self.store,
            entries,
            balance::apply_node,
            balance::restore_node,
        ) && self.persistent.as_mut().is_some_and(|p| p.vendor())
            && self.commit_boot()
    }
    fn return_to_balance(&mut self) {
        if (!self.io_queue.entries.is_empty()
            || self.persistent.as_ref().is_some_and(|p| p.has_records()))
            && self.mark_restore().is_err()
        {
            self.blocked = true;
        }
        self.queue_boot_restore();
    }
    fn queue_boot_restore(&mut self) {
        self.io_queue.queue();
        if let Some(p) = self.persistent.as_mut() {
            p.queue(true);
        }
    }
    fn sync_policy(&mut self, policy: &str) -> bool {
        let now = Instant::now();
        if self
            .policy_retry
            .as_ref()
            .is_some_and(|(name, time)| name == policy && now < *time)
        {
            return false;
        }
        let ok = self.policy_with(
            policy,
            |s, v| crate::ops::plan_global(&s.baseline, Some(v)),
            balance::apply_node,
            balance::restore_node,
        );
        self.policy_retry = (!ok).then(|| (policy.into(), now + Duration::from_secs(60)));
        if !ok {
            warn_once("zpolicy", "global policy was not applied; retry scheduled");
        }
        ok
    }
    fn policy_with<A: Into<balance::Apply>>(
        &mut self,
        policy: &str,
        plan: impl FnOnce(&Store, &str) -> Vec<Entry>,
        apply: impl FnMut(&Entry) -> A,
        mut undo: impl FnMut(&Entry) -> bool,
    ) -> bool {
        if !self.ready() {
            return false;
        }
        if self.last_policy == policy || (!policy.is_empty() && !crate::ops::policy_name(policy)) {
            return true;
        }
        self.last_policy.clear();
        self.policy.queue();
        self.policy.restore(&self.store, &mut undo);
        if self.policy.job != Job::Done {
            return false;
        }
        if !policy.is_empty()
            && !self
                .policy
                .start(&self.store, plan(&self.store, policy), apply, undo)
        {
            return false;
        }
        self.last_policy = policy.into();
        true
    }
    fn check_legacy(&self, root: &Path) -> io::Result<()> {
        let backup = root.join("chargebackup.txt");
        let state = read_trim(root.join("CurrentState"));
        let assessed = self.store.dir.join("legacy.boot").try_exists()?;
        let legacy = root.join("HalMountFallback").try_exists()?
            || root.join("CurrentAggHalState").try_exists()?
            || (self.store.baseline.is_empty()
                && (state == "Horny"
                    || (root.join("CurrentZoneState").try_exists()?
                        && state != "NotHorny"
                        && !(assessed && state == "RestoreFailed"))));
        let manual = self.store.dir.join("legacy.review");
        if legacy && !manual.try_exists()? {
            self.store.publish(
                "legacy.review",
                b"Check previous profile changes before activation\n",
            )?;
        }
        if !charge::legacy_ready(&self.store, &backup, manual.try_exists()? || !self.ready())?
            && (manual.try_exists()? || backup.try_exists()?)
        {
            return Err(io::Error::other(
                "legacy changes: reboot for charge backup or inspect unresolved markers",
            ));
        }
        Ok(())
    }
    fn prepare(&mut self, daemon: bool) -> io::Result<()> {
        if self.store.baseline_blocked {
            return Err(io::Error::other(
                "Missing, damaged or incompatible baseline; only session recovery is allowed",
            ));
        }
        self.check_legacy(Path::new(MODPATH))?;
        if daemon && self.ready() {
            let fresh = self.store.baseline.is_empty();
            self.store
                .initialize(|| crate::ops::discover(&chip::detect()))?;
            self.store.supplement(|| {
                if fresh {
                    vec![]
                } else {
                    crate::ops::discover(&chip::detect())
                }
            })?;
        }
        Ok(())
    }

    fn startup(&mut self, daemon: bool) {
        if !self.ready() || self.prepared {
            return;
        }
        if let Err(e) = self.prepare(daemon) {
            log("ERROR", &e.to_string());
            self.blocked = true;
            return;
        }
        self.prepared = true;
        if daemon && !self.boot_once() {
            self.return_to_balance();
            self.retry(Instant::now());
        }
        if self.ready() && !self.sync_policy(&read_trim(ZPOLICY)) && !self.ready() {
            self.retry(Instant::now());
        }
    }
    fn ready(&self) -> bool {
        !self.blocked
            && self.io_queue.job == Job::Done
            && self.policy.job == Job::Done
            && self.thermal == Job::Done
            && self.power == Job::Done
            && self.persistent.as_ref().is_some_and(|p| p.ready())
    }
    fn state(&self, active: bool) -> &'static str {
        if !self.ready() {
            "RestoreFailed"
        } else if active {
            "Horny"
        } else {
            "NotHorny"
        }
    }
    fn restore_profile(&mut self) -> Job {
        let before = self.profile.len();
        universal::restore_mounts(&self.store, &mut self.profile);
        balance::restore_nodes(&mut self.profile);
        universal::restore_override(&mut self.profile);
        if !self
            .profile
            .iter()
            .any(|e| e.op == crate::recovery::Op::Hal)
        {
            universal::restore_services(&mut self.profile);
        }
        if self.profile_dirty || before != self.profile.len() {
            self.profile_dirty = self.store.save(Kind::Profile, &self.profile).is_err();
        }
        if !self.profile_dirty && self.profile.is_empty() {
            Job::Done
        } else {
            Job::Pending
        }
    }
    fn restore_power(&mut self) -> Job {
        if self.charge.restore(&self.store) {
            Job::Done
        } else if self.charge.manual {
            Job::Manual
        } else {
            Job::Pending
        }
    }
    fn retry(&mut self, now: Instant) -> bool {
        self.retry_with(now, Self::restore_profile, Self::restore_power)
    }
    fn retry_with(
        &mut self,
        now: Instant,
        thermal: impl FnOnce(&mut Self) -> Job,
        power: impl FnOnce(&mut Self) -> Job,
    ) -> bool {
        if self.next.is_some_and(|deadline| now < deadline) {
            return false;
        }
        if self.thermal == Job::Pending {
            self.thermal = thermal(self);
        }
        if self.power == Job::Pending {
            self.power = power(self);
        }
        self.io_queue.restore(&self.store, balance::restore_node);
        if self.thermal == Job::Done {
            self.policy.restore(&self.store, balance::restore_node);
        }
        if let Some(p) = self.persistent.as_mut() {
            p.restore();
        }
        if self.thermal == Job::Pending
            || self.io_queue.job == Job::Pending
            || (self.policy.job == Job::Pending && self.thermal == Job::Done)
            || self.power == Job::Pending
            || self.persistent.as_ref().is_some_and(|p| p.retryable())
        {
            self.failures = self.failures.saturating_add(1);
            let delay = if self.failures < MAX_STARTUP_RESTORE_ATTEMPTS {
                5
            } else {
                (10u64 << (self.failures - MAX_STARTUP_RESTORE_ATTEMPTS).min(3)).min(60)
            };
            self.next = Some(now + Duration::from_secs(delay));
        } else {
            self.next = None;
            self.failures = 0;
        }
        self.ready()
    }
    fn apply(&mut self, profile: &Profile) -> bool {
        if !self.ready() {
            return false;
        }
        let mut entries = profile.plan(&self.store);
        let hal = profile.hal == "1" && profile.agghal == "1";
        if universal::extend_plan(&self.store, &mut entries, profile.zone == "0", hal).is_err() {
            return false;
        }
        let applied = balance::run_batch(
            &self.store,
            Kind::Profile,
            &mut self.profile,
            entries,
            |e| universal::apply(&self.store, e),
            |e| universal::undo(&self.store, e),
        );
        if !applied && !self.profile.is_empty() {
            return false;
        }
        let joyose = self.persistent.as_mut().is_some_and(|p| p.joyose());
        self.ready() && (applied || joyose)
    }
    fn queue(&mut self, profile: bool, power: bool) {
        if profile {
            if let Some(p) = self.persistent.as_mut() {
                p.queue(false);
            }
        }
        if profile && !self.profile.is_empty() && self.thermal == Job::Done {
            self.thermal = Job::Pending;
        }
        if power && !self.charge.pending.is_empty() && self.power == Job::Done {
            self.power = Job::Pending;
        }
    }
}

fn report(state: &str) -> bool {
    if let Err(e) = fs::write(STATE_FILE, state) {
        log("ERROR", &format!("cannot publish {state}: {e}"));
        return false;
    }
    update_description();
    if state == "RestoreFailed" {
        log(
            "ERROR",
            "Recovery incomplete. New profiles and Fast Charge are paused.",
        );
    }
    true
}

fn open_store(daemon: bool) -> io::Result<Store> {
    let device = run_out("getprop", &["ro.product.device"]);
    let rom = run_out("getprop", &["ro.build.fingerprint"]);
    let kernel = read_trim("/proc/sys/kernel/osrelease");
    if device.trim().is_empty() || rom.trim().is_empty() || kernel.is_empty() {
        return Err(invalid());
    }
    let identity = format!("{}|{}|{}", device.trim(), rom.trim(), kernel);
    Store::open_for_recovery(
        &Path::new(MODPATH).join(".recovery"),
        &identity,
        &read_trim("/proc/sys/kernel/random/boot_id"),
        daemon,
    )
}

fn exit_code(success: bool) -> i32 {
    i32::from(!success)
}

pub fn run_command(command: &str, args: &[String]) -> i32 {
    let daemon = command == "daemon";
    set_tag(if daemon { "service" } else { command });
    if daemon {
        while run_out("getprop", &["sys.boot_completed"]).trim() != "1" {
            sleep(7);
        }
    }
    let old = read_trim(PIDFILE);
    if old != std::process::id().to_string() && is_lickt_process(&old) && is_alive(&old) {
        log("ERROR", "LickT is already running");
        return 1;
    }
    let store = match open_store(daemon) {
        Ok(s) => s,
        Err(e) => {
            log("ERROR", &format!("Cannot open recovery data: {e}"));
            if e.kind() != io::ErrorKind::WouldBlock {
                report("RestoreFailed");
            }
            return 1;
        }
    };
    if daemon {
        write_file(PIDFILE, std::process::id().to_string());
    }
    let mut r = Recovery::new(store);
    if command == "balance" || command == "uninstall" {
        r.return_to_balance();
    }
    for attempt in 1..=MAX_STARTUP_RESTORE_ATTEMPTS {
        let done = r.retry(Instant::now());
        if r.next.is_none() || !startup_restore_should_retry(done, attempt) {
            break;
        }
        sleep(5);
    }
    if command == "uninstall" {
        return exit_code(r.persistent.as_ref().is_some_and(|p| p.ready()));
    }
    r.startup(daemon);
    if !r.ready() {
        report("RestoreFailed");
        if !daemon || r.next.is_none() {
            return 1;
        }
    }
    if daemon {
        if r.ready() && !report(r.state(false)) {
            return 1;
        }
        if r.ready() && conf_get("DISABLE_PANIC") == "1" {
            universal::panic_scan();
        }
        if r.ready() {
            sleep(10);
        }
        monitor(r);
        return 1;
    }
    if command == "balance" {
        return exit_code(report(r.state(false)) && r.policy_retry.is_none());
    }
    let policy = args.get(2).map(String::as_str).unwrap_or_default();
    let zone = args
        .get(3)
        .map(String::as_str)
        .filter(|v| !v.is_empty())
        .unwrap_or("0");
    let profile = Profile::new(
        "CLI",
        if command == "aggressive" { "1" } else { "0" },
        policy,
        zone,
        &conf_get("AggHal"),
    );
    if r.apply(&profile) && report("Horny") {
        return 0;
    }
    r.queue(true, false);
    r.retry(Instant::now());
    report(r.state(false));
    1
}

fn monitor(mut r: Recovery) {
    let mut current_profile: Option<Profile> = None;
    let mut grace_until = None;
    let mut last_monitor_summary = String::new();
    let mut attempted_charge = false;
    let mut rejected: Option<Profile> = None;
    let mut last_state = r.state(false);
    loop {
        if !r.ready() {
            r.queue(true, true);
            current_profile = None;
            grace_until = None;
            if !r.retry(Instant::now()) {
                if r.next.is_none() {
                    return;
                }
                sleep(5);
                continue;
            }
            r.startup(true);
            if !r.ready() {
                if r.next.is_none() {
                    return;
                }
                continue;
            }
            last_state = r.state(false);
            if !report(last_state) {
                return;
            }
        }
        let thermal_disabled = current_profile.is_some();
        let current_loop_state = r.state(thermal_disabled);
        let mode = {
            let m = conf_get("MODE");
            if m.is_empty() {
                "auto".to_string()
            } else {
                m
            }
        };
        let hal = conf_get("HAL");
        let mut charge = conf_get("Charge");
        if charge.is_empty() {
            charge = "0".to_string();
        }
        let global_policy = read_trim(ZPOLICY);
        let global_zone = conf_get("ZONE");
        let global_agghal = conf_get("AggHal");
        let use_hal = hal.clone();
        let use_policy = global_policy.clone();
        let use_zone = if global_zone.is_empty() {
            "1".to_string()
        } else {
            global_zone
        };
        let use_agghal = if global_agghal.is_empty() {
            "0".to_string()
        } else {
            global_agghal
        };
        let current_config = format!(
            "MODE='{}' HAL='{}' Charge='{}' policy='{}' zone='{}' agghal='{}'",
            mode, use_hal, charge, use_policy, use_zone, use_agghal
        );
        let battery_status = read_trim("/sys/class/power_supply/battery/status");

        let global_profile = Profile::new("GLOBAL", &use_hal, &use_policy, &use_zone, &use_agghal);
        let mut target_profile = if mode == "auto" {
            let (focused, visible) = scan_visible_packages();
            select_visible_profile(&focused, &visible, &global_profile)
        } else {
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
                log(
                    "INFO",
                    "grace: screen is off or locked, restoring immediately",
                );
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
        let active_package = target_profile
            .as_ref()
            .map(|profile| profile.package.clone())
            .unwrap_or_default();

        let current_decision = format!(
            "target_horny={} active_package='{}' hal='{}' policy='{}' zone='{}' agghal='{}'",
            target_horny,
            active_package,
            target_profile
                .as_ref()
                .map(|profile| profile.hal.as_str())
                .unwrap_or(&use_hal),
            target_profile
                .as_ref()
                .map(|profile| profile.policy.as_str())
                .unwrap_or(&use_policy),
            target_profile
                .as_ref()
                .map(|profile| profile.zone.as_str())
                .unwrap_or(&use_zone),
            target_profile
                .as_ref()
                .map(|profile| profile.agghal.as_str())
                .unwrap_or(&use_agghal)
        );
        let monitor_summary = format!(
            "monitor: state='{}' {} battery='{}'; {}",
            current_loop_state, current_config, battery_status, current_decision
        );
        if monitor_summary != last_monitor_summary {
            log("INFO", &monitor_summary);
            last_monitor_summary = monitor_summary;
        }

        let charging = charge == "1" && battery_status == "Charging";
        let active = !r.charge.pending.is_empty();
        let charge_action =
            fast_charge_transition(&mode, charging, active, active && !r.charge.connected());
        if !charging || mode != "auto" {
            attempted_charge = false;
        }
        let transition = transition_kind(
            current_profile.as_ref(),
            target_profile.as_ref(),
            thermal_disabled,
        );
        let restore = matches!(
            transition,
            Transition::RestoreToNormal | Transition::SwitchProfile
        );
        let disable = charge_action == FastChargeTransition::Disable;
        if restore || disable {
            if transition == Transition::RestoreToNormal {
                r.return_to_balance();
            }
            r.queue(restore, disable);
            r.retry(Instant::now());
            if restore {
                current_profile = None;
                grace_until = None;
            }
            if disable && r.power == Job::Done {
                notify("Fast Charge", "Charging settings restored");
            }
        }
        if r.ready() && current_profile.is_none() {
            if !r.sync_policy(&global_policy) {
                r.retry(Instant::now());
            } else if transition == Transition::RestoreToNormal {
                notify("Thermal", "Balance mode restored");
            }
        }
        if rejected != target_profile {
            rejected = None;
        }
        if r.ready() && rejected.is_none() && current_profile.is_none() {
            if let Some(profile) = target_profile {
                if r.apply(&profile) {
                    notify(
                        "Thermal",
                        if profile.hal == "1" {
                            "Aggressive mode active"
                        } else {
                            "Amature mode active"
                        },
                    );
                    current_profile = Some(profile);
                } else {
                    log("ERROR", "Profile could not be applied. Restoring changes.");
                    rejected = Some(profile);
                    r.queue(true, false);
                    r.retry(Instant::now());
                }
            }
        }
        if r.ready() && charge_action == FastChargeTransition::Enable && !attempted_charge {
            attempted_charge = true;
            if r.charge.start(&r.store) {
                notify("Fast Charge", "Fast Charge enabled");
            } else {
                log("WARNING", "Fast Charge unavailable for this session");
                r.queue(false, true);
                r.retry(Instant::now());
            }
        }
        let state = r.state(current_profile.is_some());
        if state != last_state {
            if !report(state) {
                r.queue(true, true);
                r.retry(Instant::now());
                return;
            }
            last_state = state;
        }
        sleep(5);
    }
}

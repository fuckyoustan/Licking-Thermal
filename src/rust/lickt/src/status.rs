use crate::config::{DIR, STATE};
use crate::sys::Env;
use std::fs;

pub const NORMAL: &str = "😴 Normal mode Apply";
pub const CHARGE_ON: &str = "⚡ Fast Charge Enabled: higher battery current";
pub const CHARGE_OFF: &str = "🔋 Fast Charge Disabled: Restoring normal charging current.";

pub fn applied(aggressive: bool, app: &str) -> String {
    let level = if aggressive {
        "🚀 Aggressive"
    } else {
        "🤡 Amature"
    };
    format!("{level} mode Apply for {app}")
}

pub fn notify(env: &Env, tag: &str, text: &str) {
    let cmd = format!("cmd notification post -S bigtext -t 'Licking Thermal 💦' '{tag}' '{text}'");
    env.run("su", &["-lp", "2000", "-c", &cmd]);
}

/// Writes the state file for the WebUI and the status tag in module.prop.
pub fn publish(env: &Env, active: bool) {
    let state = if active { "Horny" } else { "NotHorny" };
    env.create_parent(STATE);
    let _ = fs::write(env.path(STATE), state);
    let prop = env.path(&format!("{DIR}/module.prop"));
    let Ok(text) = fs::read_to_string(&prop) else {
        return;
    };
    let status = if active {
        "[ ✨ Running ]"
    } else {
        "[ 😴 Balance Mode ]"
    };
    let out: String = text
        .lines()
        .map(|l| match l.strip_prefix("description=") {
            Some(d) => {
                let d = d
                    .split_once("] ")
                    .filter(|_| d.starts_with('['))
                    .map_or(d, |(_, rest)| rest);
                format!("description={status} {d}\n")
            }
            None => format!("{l}\n"),
        })
        .collect();
    let tmp = prop.with_extension("prop.tmp");
    if fs::write(&tmp, out).is_ok() {
        let _ = fs::rename(tmp, prop);
    }
}

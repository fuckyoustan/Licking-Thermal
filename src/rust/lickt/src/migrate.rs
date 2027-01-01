//! Carries settings from a module-folder install into the config folder.

use crate::config::{APPS, CONF, GAMES, ZPOLICY};
use crate::sys::Env;
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;
use std::io;

/// `old` is the installed module, `new` the one being flashed. Saved settings win.
pub fn run(env: &Env, old: &str, new: &str) -> io::Result<()> {
    for (dest, name) in [(CONF, "thermal.conf"), (ZPOLICY, "zpolicy")] {
        if let Some(text) = env.read(&format!("{old}/{name}")) {
            if env.read(dest).is_none() {
                store(env, dest, &text)?;
            }
        }
    }
    if env.read(APPS).is_none() {
        if let Some(text) = env.read(&format!("{old}/AppConfigs.txt")) {
            store(env, APPS, &to_json(&text))?;
        }
    }
    let previous = env
        .read(GAMES)
        .or_else(|| env.read(&format!("{old}/PornArchive/PornCategories.txt")));
    let detected = env.read(&format!("{new}/PornArchive/PornCategories.txt"));
    let games: BTreeSet<&str> = [&previous, &detected]
        .into_iter()
        .flatten()
        .flat_map(|list| list.lines().map(str::trim))
        .filter(|l| !l.is_empty())
        .collect();
    store(
        env,
        GAMES,
        &games.into_iter().collect::<Vec<_>>().join("\n"),
    )
}

fn store(env: &Env, path: &str, text: &str) -> io::Result<()> {
    env.create_parent(path);
    std::fs::write(env.path(path), format!("{text}\n"))
}

/// Old lines are `pkg:aggressive:policy:kill_zone:disable_hal`, trailing fields optional.
fn to_json(old: &str) -> String {
    let mut apps = Map::new();
    for line in old.lines() {
        let mut fields = line.trim().split(':');
        let Some(pkg) = fields.next().filter(|p| !p.is_empty()) else {
            continue;
        };
        let mut app = Map::new();
        for key in ["aggressive", "policy", "kill_zone", "disable_hal"] {
            match fields.next() {
                Some(v) if key == "policy" => app.insert(key.into(), json!(v)),
                Some(v) if !v.is_empty() => app.insert(key.into(), json!(v == "1")),
                _ => None,
            };
        }
        apps.insert(pkg.into(), Value::Object(app));
    }
    format!("{:#}", Value::Object(apps))
}

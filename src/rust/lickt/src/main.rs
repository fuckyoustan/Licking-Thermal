mod backup;
mod charge;
mod chip;
mod config;
mod migrate;
mod monitor;
mod report;
mod status;
mod sys;
#[cfg(test)]
mod tests;
mod tweaks;

use backup::Backup;
use config::{Config, Profile, DIR, LOG, STATE, ZPOLICY};
use monitor::Decider;
use std::fs;
use std::io::Write;
use std::thread::sleep;
use std::time::Duration;
use sys::Env;

const POLL: Duration = Duration::from_secs(5);
const LOG_LIMIT: u64 = 256 * 1024;

fn main() {
    let env = Env::real();
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["daemon"] => daemon(&env),
        ["policy", name] => {
            tweaks::set_policy(&env, name);
            env.create_parent(ZPOLICY);
            let _ = fs::write(ZPOLICY, name);
        }
        ["panic", state @ ("on" | "off")] => match Backup::load(&env) {
            // "on" means the "disable kernel panic" switch is on.
            Some(b) => tweaks::set_panic(&env, state == "on", &b),
            None => fail("no backup yet, wait for the daemon to start"),
        },
        ["report"] => match report::save(&env) {
            Ok(path) => println!("{path}"),
            Err(e) => fail(&e.to_string()),
        },
        ["migrate", old, new] => {
            if let Err(e) = migrate::run(&env, old, new) {
                fail(&e.to_string());
            }
        }
        _ => fail(
            "usage: lickt daemon | policy <name> | panic on|off | report | migrate <old> <new>",
        ),
    }
}

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(1);
}

fn log(message: &str) {
    Env::real().create_parent(LOG);
    if fs::metadata(LOG).is_ok_and(|m| m.len() > LOG_LIMIT) {
        let _ = fs::rename(LOG, format!("{LOG}.old"));
    }
    let stamp = Env::real().run("date", &["+%m-%d %H:%M:%S"]);
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(LOG) {
        let _ = writeln!(f, "[{stamp}] {message}");
    }
}

fn block_queues(env: &Env) {
    for file in ["iostats", "rotational", "add_random", "iosched/slice_idle"] {
        for p in env.glob(&format!("/sys/block/*/queue/{file}")) {
            env.write(&p, "0");
        }
    }
}

fn daemon(env: &Env) {
    // One instance only: two daemons applying at once is what this rewrite removes.
    let lock =
        fs::File::create(format!("{DIR}/daemon.lock")).unwrap_or_else(|e| fail(&e.to_string()));
    if lock.try_lock().is_err() {
        fail("daemon already running");
    }
    while env.run("getprop", &["sys.boot_completed"]) != "1" {
        sleep(Duration::from_secs(5));
    }
    // Vendor init keeps writing nodes for a moment after boot.
    sleep(Duration::from_secs(10));

    let chip = chip::detect(env);
    let was_active = env.read(STATE).as_deref() == Some("Horny");
    let backup = Backup::load_or_capture(env, chip);
    log(&format!(
        "started: chip {chip:?}, {} values backed up",
        backup.values.len()
    ));

    // A restart within the same boot may find a profile still applied.
    if backup.reused && was_active {
        tweaks::restore(env, chip, &backup, Config::load(env).policy.as_deref());
    }
    status::publish(env, false);
    block_queues(env);

    let config = Config::load(env);
    if let Some(policy) = &config.policy {
        tweaks::set_policy(env, policy);
    }
    if config.disable_panic {
        tweaks::set_panic(env, true, &backup);
    }
    charge::disable(env);

    let mut decider = Decider::default();
    let mut screen = monitor::Screen::find(env);
    let mut wanted: Option<Profile> = None;
    let mut name = String::new();
    let mut charger = charge::Controller::default();
    let mut active = false;
    loop {
        let config = Config::load(env);
        if config.static_mode {
            wanted = Some(config.global_profile());
            name = "static mode".into();
        } else if screen.is_off(env) {
            // Nothing can change the app list with the screen off.
        } else if let Some(recent) = monitor::recents(env) {
            // A failed read keeps the last answer instead of dropping the profile.
            let game = config.first_game(&recent);
            name = game
                .as_ref()
                .map(|(pkg, _)| pkg.to_string())
                .unwrap_or_default();
            wanted = game.map(|(_, profile)| profile);
        }

        if let Some(change) = decider.step(wanted.clone()) {
            // Always from stock, so nothing stacks between profiles.
            if active {
                tweaks::restore(env, chip, &backup, config.policy.as_deref());
            }
            active = change.is_some();
            match &change {
                Some(p) => {
                    tweaks::apply(env, chip, p, &backup);
                    let level = if p.aggressive {
                        "Aggressive"
                    } else {
                        "Amature"
                    };
                    status::notify(env, "Tag", &status::applied(p.aggressive, &name));
                    log(&format!("{level} applied for {name}"));
                }
                None => {
                    status::notify(env, "Tag", status::NORMAL);
                    log("normal mode restored");
                }
            }
            status::publish(env, change.is_some());
        }

        let requested = config.fast_charge && !config.static_mode;
        if let Some(on) = charger.step(env, requested) {
            let (notice, line) = if on {
                (status::CHARGE_ON, "fast charge on")
            } else {
                (status::CHARGE_OFF, "fast charge off")
            };
            status::notify(env, "FastCharge", notice);
            log(line);
        }
        sleep(POLL);
    }
}

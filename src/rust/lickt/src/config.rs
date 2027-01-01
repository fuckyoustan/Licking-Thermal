use crate::sys::Env;
use std::collections::{HashMap, HashSet};

pub const DIR: &str = "/data/adb/modules/LickingT";

/// Runtime files live outside the module so an update does not wipe them.
macro_rules! data {
    ($file:literal) => {
        concat!("/data/adb/.config/LickingT/", $file)
    };
}
pub const LOG: &str = data!("debug/LickT.log");
pub const STATE: &str = data!("API/CurrentState");
pub const ORIGINALS: &str = data!("originals.backup");
pub const CHARGE_BACKUP: &str = data!("chargebackup.txt");

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Profile {
    pub aggressive: bool,
    /// true: chmod 000 the thermal nodes. false: spoof zone temps to 30C.
    pub kill_zone: bool,
    pub disable_hal: bool,
    pub policy: Option<String>,
}

#[derive(Default)]
pub struct Config {
    pub static_mode: bool,
    pub fast_charge: bool,
    pub disable_panic: bool,
    pub policy: Option<String>,
    global: (bool, bool, bool),
    apps: HashMap<String, Profile>,
    games: HashSet<String>,
}

impl Config {
    pub fn parse(conf: &str, app_configs: &str, games: &str, zpolicy: &str) -> Self {
        let kv: HashMap<&str, &str> = conf
            .lines()
            .filter_map(|l| l.trim().split_once('='))
            .map(|(k, v)| (k, v.trim_matches('"')))
            .collect();
        let on = |k: &str| kv.get(k) == Some(&"1");
        let text = |s: &str| (!s.trim().is_empty()).then(|| s.trim().to_string());
        let global = (on("HAL"), on("ZONE"), on("AggHal"));
        let policy = text(zpolicy);
        let apps = app_configs
            .lines()
            .filter_map(|line| {
                let mut f = line.trim().split(':');
                let pkg = f.next().filter(|p| !p.is_empty())?;
                let mut flag = |default: bool| {
                    f.next()
                        .filter(|v| !v.is_empty())
                        .map_or(default, |v| v == "1")
                };
                let aggressive = flag(global.0);
                let own_policy = f.next().and_then(text).or_else(|| policy.clone());
                let mut flag = |default: bool| {
                    f.next()
                        .filter(|v| !v.is_empty())
                        .map_or(default, |v| v == "1")
                };
                let kill_zone = flag(global.1);
                let hal = flag(global.2);
                let profile = Profile {
                    aggressive,
                    kill_zone,
                    disable_hal: aggressive && hal,
                    policy: own_policy,
                };
                Some((pkg.to_string(), profile))
            })
            .collect();
        Config {
            static_mode: kv
                .get("MODE")
                .is_some_and(|m| m.eq_ignore_ascii_case("static")),
            fast_charge: on("Charge"),
            disable_panic: on("DISABLE_PANIC"),
            policy,
            global,
            apps,
            games: games.lines().filter_map(text).collect(),
        }
    }

    pub fn load(env: &Env) -> Self {
        let read = |name: &str| env.read(&format!("{DIR}/{name}")).unwrap_or_default();
        Config::parse(
            &read("thermal.conf"),
            &read("AppConfigs.txt"),
            &read("PornArchive/PornCategories.txt"),
            &read("zpolicy"),
        )
    }

    pub fn global_profile(&self) -> Profile {
        let (aggressive, kill_zone, hal) = self.global;
        Profile {
            aggressive,
            kill_zone,
            disable_hal: aggressive && hal,
            policy: self.policy.clone(),
        }
    }

    /// The most recently used app that has a profile.
    pub fn first_game<'a>(&self, recent: &'a [String]) -> Option<(&'a str, Profile)> {
        recent
            .iter()
            .find_map(|pkg| self.profile_for(pkg).map(|p| (pkg.as_str(), p)))
    }

    pub fn profile_for(&self, pkg: &str) -> Option<Profile> {
        self.apps
            .get(pkg)
            .cloned()
            .or_else(|| self.games.contains(pkg).then(|| self.global_profile()))
    }
}

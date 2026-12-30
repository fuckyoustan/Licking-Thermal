use crate::config::Profile;
use crate::sys::Env;

/// Packages in recents, newest first. A game stays listed while a popup app is in use.
pub fn parse_recents(dumpsys: &str) -> Option<Vec<String>> {
    if dumpsys.is_empty() {
        return None;
    }
    let packages = dumpsys.lines().filter_map(|l| {
        let (_, activity) = l.split_once("realActivity=")?;
        let (pkg, _) = activity.trim_start_matches('{').split_once('/')?;
        Some(pkg.to_string())
    });
    Some(packages.collect())
}

pub fn recents(env: &Env) -> Option<Vec<String>> {
    parse_recents(&env.run("dumpsys", &["activity", "recents"]))
}

/// Reports a new target only after two equal polls, so fast app switches apply nothing.
#[derive(Default)]
pub struct Decider {
    applied: Option<Profile>,
    pending: Option<Option<Profile>>,
}

impl Decider {
    pub fn step(&mut self, wanted: Option<Profile>) -> Option<Option<Profile>> {
        if wanted == self.applied {
            self.pending = None;
            return None;
        }
        if self.pending.as_ref() != Some(&wanted) {
            self.pending = Some(wanted);
            return None;
        }
        self.pending = None;
        self.applied = wanted.clone();
        Some(wanted)
    }
}

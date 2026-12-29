use crate::recovery::{Entry, Kind, Op, Store};
use crate::universal::identity;
use crate::util::{run, run_out, warn_once};
use std::{fs, path::Path};

pub const PACKAGE: &str = "com.xiaomi.joyose";
pub const FILES: [&str; 3] = ["config", "thermal.dump", "thermal_history.dump"];
const ROOT: &str = "/data/vendor/thermal";

fn transfer(from: &Path, to: &Path, owns: impl Fn(&Path) -> bool) -> bool {
    if fs::symlink_metadata(to).is_ok() {
        if !owns(to) {
            return false;
        }
        if matches!(from.try_exists(), Ok(false)) {
            return true;
        }
    } else if !owns(from) || fs::hard_link(from, to).is_err() {
        return false;
    }
    if !owns(to) || !owns(from) {
        return false;
    }
    fs::remove_file(from).is_ok() && owns(to)
}
fn move_vendor(e: &Entry, restore: bool) -> bool {
    let dir = Path::new(ROOT);
    if fs::canonicalize(dir).as_deref().ok() != Some(dir) {
        return false;
    }
    let normal = dir.join(&e.path);
    let hidden = dir.join(format!(".lickt-{}", e.path));
    let owns = |p: &Path| {
        fs::symlink_metadata(p).is_ok_and(|m| m.is_file())
            && identity(p).ok().as_ref() == Some(&e.value)
    };
    if restore {
        transfer(&hidden, &normal, owns)
    } else {
        transfer(&normal, &hidden, owns)
    }
}
fn package(dump: &str) -> Option<(String, bool)> {
    let mut lines = dump
        .lines()
        .map(str::trim)
        .skip_while(|l| !l.starts_with("Package [com.xiaomi.joyose] "));
    lines.next()?;
    let (mut path, mut version, mut installed) = (None, None, None);
    for l in lines.take_while(|l| !l.starts_with("Package [")) {
        if let Some(p) = l.strip_prefix("codePath=") {
            if path.replace(p).is_some()
                || !["/system/", "/system_ext/", "/product/", "/vendor/", "/odm/"]
                    .iter()
                    .any(|root| p.starts_with(root))
            {
                return None;
            }
        } else if let Some(v) = l.strip_prefix("versionCode=") {
            if version
                .replace(v.split_whitespace().next()?.parse::<u64>().ok()?)
                .is_some()
            {
                return None;
            }
        } else if let Some(user) = l.strip_prefix("User 0:") {
            if !user.split_whitespace().any(|s| s == "enabled=0") || installed.is_some() {
                return None;
            }
            installed = Some(
                user.split_whitespace()
                    .find_map(|s| s.strip_prefix("installed="))?
                    .parse::<bool>()
                    .ok()?,
            );
        }
    }
    Some((format!("{}:{}", path?, version?), installed?))
}
fn query() -> Option<(String, bool)> {
    package(&run_out("dumpsys", &["package", PACKAGE]))
}
fn joyose_entry((guard, installed): (String, bool)) -> Option<Entry> {
    let mut e = Entry::new(Op::Joyose, PACKAGE, "installed", 0, "absent");
    e.guard = guard;
    installed.then_some(e)
}
fn change_package(e: &Entry, restore: bool) -> bool {
    let Some((id, installed)) = query() else {
        return false;
    };
    if id != e.guard {
        return false;
    }
    if installed == restore {
        return true;
    }
    if restore {
        run(
            "cmd",
            &["package", "install-existing", "--user", "0", PACKAGE],
        );
    } else {
        run(
            "cmd",
            &["package", "uninstall", "-k", "--user", "0", PACKAGE],
        );
    }
    query() == Some((id, restore))
}

pub struct Persistent {
    store: Store,
    files: Vec<Entry>,
    app: Vec<Entry>,
    restore_files: bool,
    restore_app: bool,
    pub manual: bool,
}
impl Persistent {
    pub fn load(store: Store) -> Self {
        let files = store.load(Kind::Vendor);
        let app = store.load(Kind::Joyose);
        let manual = files.is_err() || app.is_err();
        let (boot, files) = files.ok().flatten().unwrap_or_default();
        let (_, app) = app.ok().flatten().unwrap_or_default();
        Self {
            restore_files: !files.is_empty() && boot != store.boot,
            restore_app: !app.is_empty(),
            store,
            files,
            app,
            manual,
        }
    }
    pub fn ready(&self) -> bool {
        !self.manual && !self.restore_files && !self.restore_app
    }
    pub fn retryable(&self) -> bool {
        self.restore_app || (self.restore_files && !self.manual)
    }
    pub fn queue(&mut self, include_vendor: bool) {
        self.restore_app |= !self.app.is_empty();
        self.restore_files |= include_vendor && !self.files.is_empty();
    }
    pub fn restore(&mut self) {
        if self.restore_app {
            self.app.retain(|e| !change_package(e, true));
            self.restore_app = !self.app.is_empty() || self.store.save(Kind::Joyose, &[]).is_err();
        }
        if self.restore_files {
            let before = self.files.len();
            self.files.retain(|e| !move_vendor(e, true));
            if self.files.len() != before || self.files.is_empty() {
                self.restore_files =
                    self.store.save(Kind::Vendor, &self.files).is_err() || !self.files.is_empty();
            }
            if !self.files.is_empty() {
                self.manual = true;
                warn_once(ROOT, "restore conflict; preserve both files for review");
            }
        }
    }
    pub fn vendor(&mut self) -> bool {
        if !self.files.is_empty() || !self.ready() {
            return false;
        }
        let dir = Path::new(ROOT);
        let mut entries = vec![];
        for name in FILES {
            let path = dir.join(name);
            if !fs::symlink_metadata(&path).is_ok_and(|m| m.is_file())
                || fs::symlink_metadata(dir.join(format!(".lickt-{name}"))).is_ok()
            {
                continue;
            }
            if let Ok(id) = identity(&path) {
                entries.push(Entry::new(Op::Vendor, name, &id, 0, "hidden"));
            }
        }
        if entries.is_empty() {
            return true;
        }
        if self.store.save(Kind::Vendor, &entries).is_err() {
            warn_once(ROOT, "cannot save vendor backup");
            return true;
        }
        self.files = entries;
        let mut failed = false;
        self.files.retain(|e| {
            if failed || move_vendor(e, false) {
                return true;
            }
            warn_once(&e.path, "vendor move failed");
            failed = !move_vendor(e, true);
            failed
        });
        if failed || self.store.save(Kind::Vendor, &self.files).is_err() {
            self.restore_files = true;
            return false;
        }
        true
    }
    pub fn joyose(&mut self) -> bool {
        let Some(e) = query().and_then(joyose_entry) else {
            warn_once(PACKAGE, "no verifiable installed system package for user 0");
            return false;
        };
        if self
            .store
            .save(Kind::Joyose, std::slice::from_ref(&e))
            .is_err()
        {
            warn_once(PACKAGE, "cannot save package state");
            return false;
        }
        self.app.push(e);
        if change_package(&self.app[0], false) {
            return true;
        }
        self.queue(false);
        self.restore();
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vendor_conflict() {
        let dir = crate::recovery::tests::dir("conflict");
        fs::create_dir(&dir).unwrap();
        let old = dir.join(".config");
        let new = dir.join("config");
        fs::write(&old, "original").unwrap();
        fs::write(&new, "rom").unwrap();
        assert!(!transfer(&old, &new, |p| fs::read(p).unwrap() == b"original"));
        assert_eq!(fs::read(&new).unwrap(), b"rom");
        assert_eq!(fs::read(&old).unwrap(), b"original");
        fs::remove_file(&new).unwrap();
        assert!(transfer(&old, &new, |p| fs::read(p).unwrap() == b"original"));
        assert_eq!(fs::read(&new).unwrap(), b"original");
        assert!(!old.exists());
    }
    #[test]
    fn joyose_absent() {
        let dump="Package [com.xiaomi.joyose] (abc):\n codePath=/system/app/Joyose\n versionCode=123 minSdk=29\n User 0: installed=false enabled=0";
        let mut installs = 0;
        let state = package(dump).unwrap();
        assert!(joyose_entry(state).is_none());
        if joyose_entry(package(dump).unwrap()).is_some() {
            installs += 1;
        }
        assert_eq!(installs, 0);
        assert!(joyose_entry(package(&dump.replace("false", "true")).unwrap()).is_some());
        assert!(package(&dump.replace("/system/", "/data/")).is_none());
    }
    #[test]
    fn reboot_pending() {
        let root = crate::recovery::tests::dir("persist");
        let s = Store::open(&root, "id", "one", true).unwrap();
        s.save(
            Kind::Vendor,
            &[Entry::new(Op::Vendor, "config", "1:2", 0, "hidden")],
        )
        .unwrap();
        drop(s);
        for boot in ["one", "two"] {
            let p = Persistent::load(Store::open(&root, "id", boot, true).unwrap());
            assert_eq!(p.ready(), boot == "one");
            assert_eq!(p.files.len(), 1);
        }
    }
}

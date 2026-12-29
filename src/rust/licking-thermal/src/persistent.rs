use crate::recovery::{Entry, Kind, Op, Store};
use crate::universal::identity;
use crate::util::{run, run_out, warn_once};
use std::{fs, path::Path};

pub const PACKAGE: &str = "com.xiaomi.joyose";
pub const FILES: [&str; 3] = ["config", "thermal.dump", "thermal_history.dump"];
const ROOT: &str = "/data/vendor/thermal";

#[cfg(any(target_os = "android", target_os = "linux"))]
fn move_exclusive(from: &Path, to: &Path) -> bool {
    use std::ffi::{c_long, CString};
    use std::os::unix::ffi::OsStrExt;
    // Android API 21 lacks the libc renameat2 wrapper. A kernel without
    // RENAME_NOREPLACE must leave the original in place.
    #[cfg(any(target_arch = "aarch64", target_arch = "riscv64"))]
    const RENAMEAT2: c_long = 276;
    #[cfg(target_arch = "arm")]
    const RENAMEAT2: c_long = 382;
    #[cfg(target_arch = "x86_64")]
    const RENAMEAT2: c_long = 316;
    #[cfg(target_arch = "x86")]
    const RENAMEAT2: c_long = 353;
    unsafe extern "C" {
        fn syscall(number: c_long, ...) -> c_long;
    }
    let (Ok(from), Ok(to)) = (
        CString::new(from.as_os_str().as_bytes()),
        CString::new(to.as_os_str().as_bytes()),
    ) else {
        return false;
    };
    const AT_FDCWD: c_long = -100;
    // Both NUL-terminated buffers live through this synchronous call.
    unsafe {
        syscall(
            RENAMEAT2,
            AT_FDCWD,
            from.as_ptr(),
            AT_FDCWD,
            to.as_ptr(),
            1 as c_long,
        ) == 0
    }
}
#[cfg(windows)]
fn move_exclusive(from: &Path, to: &Path) -> bool {
    use std::os::windows::ffi::OsStrExt;
    unsafe extern "system" {
        fn MoveFileW(from: *const u16, to: *const u16) -> i32;
    }
    let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    unsafe { MoveFileW(wide(from).as_ptr(), wide(to).as_ptr()) != 0 }
}
fn transfer(from: &Path, to: &Path, owns: impl Fn(&Path) -> bool) -> bool {
    let absent = |p: &Path| {
        fs::symlink_metadata(p).is_err_and(|err| err.kind() == std::io::ErrorKind::NotFound)
    };
    if absent(to) && (!owns(from) || !move_exclusive(from, to)) {
        return false;
    }
    if !owns(to) || !absent(from) {
        return false;
    }
    #[cfg(unix)]
    if !to
        .parent()
        .is_some_and(|dir| fs::File::open(dir).and_then(|f| f.sync_all()).is_ok())
    {
        return false;
    }
    true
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
fn restore_package(e: &Entry) -> bool {
    let Some((id, installed)) = query() else {
        return false;
    };
    if id != e.guard {
        return false;
    }
    if installed {
        return true;
    }
    run(
        "cmd",
        &["package", "install-existing", "--user", "0", PACKAGE],
    ) && query() == Some((id, true))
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
        let mut manual = files.is_err() || app.is_err();
        let (boot, files) = files.ok().flatten().unwrap_or_default();
        let (_, app) = app.ok().flatten().unwrap_or_default();
        let uncertain = app.iter().any(|e| e.applied == "attempt");
        manual |= uncertain;
        Self {
            restore_files: !files.is_empty() && boot != store.boot,
            restore_app: !app.is_empty() && !uncertain,
            store,
            files,
            app,
            manual,
        }
    }
    pub fn ready(&self) -> bool {
        !self.manual && !self.restore_files && !self.restore_app
    }
    pub fn has_records(&self) -> bool {
        !self.files.is_empty() || !self.app.is_empty()
    }
    pub fn retryable(&self) -> bool {
        self.restore_app || (self.restore_files && !self.manual)
    }
    pub fn queue(&mut self, include_vendor: bool) {
        self.restore_app |= self.app.iter().any(|e| e.applied == "absent");
        self.restore_files |= include_vendor && !self.files.is_empty();
    }
    pub fn restore(&mut self) {
        if self.restore_app {
            self.app.retain(|e| !restore_package(e));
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
        self.remove_package(e, query, || {
            run(
                "cmd",
                &["package", "uninstall", "-k", "--user", "0", PACKAGE],
            )
        })
    }
    fn remove_package(
        &mut self,
        mut e: Entry,
        mut state: impl FnMut() -> Option<(String, bool)>,
        remove: impl FnOnce() -> bool,
    ) -> bool {
        e.applied = "attempt".into();
        if self
            .store
            .save(Kind::Joyose, std::slice::from_ref(&e))
            .is_err()
        {
            warn_once(PACKAGE, "cannot save package state");
            return false;
        }
        let present = Some((e.guard.clone(), true));
        if state() != present {
            self.manual |= self.store.save(Kind::Joyose, &[]).is_err();
            return false;
        }
        let sent = remove();
        let after = state();
        if after == present {
            self.manual |= self.store.save(Kind::Joyose, &[]).is_err();
            return false;
        }
        if !sent || after != Some((e.guard.clone(), false)) {
            self.manual = true;
            warn_once(PACKAGE, "unverified package change; manual review required");
            return false;
        }
        e.applied = "absent".into();
        self.app.push(e);
        if self.store.save(Kind::Joyose, &self.app).is_ok() {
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
    fn vendor_replacement_survives_transfer() {
        let dir = crate::recovery::tests::dir("replacement");
        fs::create_dir(&dir).unwrap();
        let normal = dir.join("config");
        let hidden = dir.join(".lickt-config");
        fs::write(&normal, "original").unwrap();
        let swapped = std::cell::Cell::new(false);
        let moved = transfer(&normal, &hidden, |p| {
            let owned = fs::read(p).is_ok_and(|v| v == b"original");
            if p == hidden && hidden.exists() && !swapped.replace(true) {
                if normal.exists() {
                    fs::rename(&normal, dir.join("previous")).unwrap();
                }
                fs::write(&normal, "rom").unwrap();
            }
            owned
        });
        assert!(moved || normal.exists());
        assert_eq!(fs::read(hidden).unwrap(), b"original");
        assert!(swapped.get());
        assert_eq!(fs::read(normal).unwrap(), b"rom");
    }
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
    fn independently_removed_joyose_has_no_restore_owner() {
        let root = crate::recovery::tests::dir("joyose-race");
        let mut p = Persistent::load(Store::open(&root, "id", "one", true).unwrap());
        let e = joyose_entry(("id".into(), true)).unwrap();
        assert!(!p.remove_package(e, || Some(("id".into(), false)), || panic!()));
        assert!(p.ready());
        assert!(p.app.is_empty());
        assert!(!root.join("joyose").exists());
    }
    #[test]
    fn interrupted_joyose_does_not_install_on_uncertain_ownership() {
        let root = crate::recovery::tests::dir("joyose-interrupt");
        let s = Store::open(&root, "id", "one", true).unwrap();
        let mut e = joyose_entry(("id".into(), true)).unwrap();
        e.applied = "attempt".into();
        s.save(Kind::Joyose, &[e]).unwrap();
        let p = Persistent::load(s);
        assert!(!p.ready());
        assert!(!p.retryable());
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

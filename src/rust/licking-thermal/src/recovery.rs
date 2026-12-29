use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Queue,
    Policy,
    Vendor,
    Joyose,
    Baseline,
    Supplement,
    Profile,
    Charge,
}
impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::Queue => "queue",
            Self::Policy => "policy",
            Self::Vendor => "vendor",
            Self::Joyose => "joyose",
            Self::Baseline => "baseline",
            Self::Supplement => "supplement",
            Self::Profile => "profile",
            Self::Charge => "charge",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Vendor,
    Joyose,
    Report,
    Command,
    Node,
    Mode,
    Spoof,
    Hal,
    Service,
    Override,
    Charge,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub op: Op,
    pub path: String,
    pub value: String,
    pub mode: u32,
    pub applied: String,
    pub guard: String,
}

impl Entry {
    fn key(&self) -> (&str, &str) {
        (
            &self.path,
            if self.op == Op::Command {
                self.value.split_whitespace().next().unwrap_or_default()
            } else {
                ""
            },
        )
    }
    pub fn new(op: Op, path: &str, value: &str, mode: u32, applied: &str) -> Self {
        Self {
            op,
            path: path.into(),
            value: value.into(),
            mode,
            applied: applied.into(),
            guard: String::new(),
        }
    }
    fn valid(&self, kind: Kind) -> bool {
        let p = self.path.as_str();
        if self.mode > 0o777
            || !field(p)
            || p.contains(['\\', ' '])
            || p.split('/').any(|s| matches!(s, "." | ".."))
            || p.contains("//")
            || [&self.value, &self.applied, &self.guard]
                .iter()
                .any(|s| s.chars().any(char::is_control))
        {
            return false;
        }
        if (kind == Kind::Charge) != (self.op == Op::Charge)
            || (kind == Kind::Queue && (self.op != Op::Node || !crate::ops::queue_node(p)))
            || (kind == Kind::Policy && (self.op != Op::Node || !crate::ops::policy_node(p)))
            || (kind == Kind::Vendor) != (self.op == Op::Vendor)
            || (kind == Kind::Joyose) != (self.op == Op::Joyose)
        {
            return false;
        }
        match self.op {
            Op::Vendor => {
                crate::persistent::FILES.contains(&p)
                    && field(&self.value)
                    && self.applied == "hidden"
            }
            Op::Joyose => {
                p == crate::persistent::PACKAGE
                    && self.value == "installed"
                    && matches!(self.applied.as_str(), "absent" | "attempt")
                    && field(&self.guard)
            }
            Op::Report => {
                matches!(kind, Kind::Baseline | Kind::Supplement) && crate::mtk::valid(self)
            }
            Op::Command => kind == Kind::Profile && crate::mtk::valid(self),
            Op::Service => {
                kind == Kind::Profile
                    && matches!(self.guard.as_str(), "" | "init" | "mqsas")
                    && p.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"._-@".contains(&b))
                    && self.value == "running"
                    && self.applied == "stopped"
            }
            Op::Override => {
                kind == Kind::Profile
                    && p == "thermalservice"
                    && self.applied == "0"
                    && matches!(
                        self.value.as_str(),
                        "reset" | "1" | "2" | "3" | "4" | "5" | "6"
                    )
            }
            Op::Spoof | Op::Hal => {
                kind == Kind::Profile && crate::universal::mount_path(self.op, p)
            }
            Op::Mode => {
                p.starts_with("/sys/devices/virtual/thermal/")
                    || (p.starts_with("/sys/devices/") && p.contains(".mali/"))
            }
            Op::Node => field(&self.value) && crate::ops::known_node(p),
            Op::Charge => field(&self.value) && field(&self.guard) && crate::charge::valid(self),
        }
    }
}

fn field(s: &str) -> bool {
    !s.trim().is_empty() && !s.chars().any(char::is_control)
}
pub fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "invalid or incompatible recovery record",
    )
}

fn checksum(data: &str) -> u64 {
    data.bytes().fold(0xcbf29ce484222325, |n, b| {
        (n ^ u64::from(b)).wrapping_mul(0x100000001b3)
    })
}

pub struct Store {
    pub dir: PathBuf,
    pub boot: String,
    identity: String,
    _lock: File,
    pub baseline: Vec<Entry>,
    pub baseline_blocked: bool,
    supplemented: bool,
}

impl Store {
    pub fn persistent(&self) -> io::Result<Self> {
        let dir = if self.dir == Path::new(crate::util::MODPATH).join(".recovery") {
            PathBuf::from("/data/adb/LickingT-recovery")
        } else {
            self.dir.join("persistent")
        };
        Self::open_for_recovery(&dir, &self.identity, &self.boot, true)
    }
    #[cfg(test)]
    pub fn open(dir: &Path, identity: &str, boot: &str, create: bool) -> io::Result<Self> {
        let store = Self::open_for_recovery(dir, identity, boot, create)?;
        if store.baseline_blocked {
            return Err(invalid());
        }
        Ok(store)
    }
    pub fn open_for_recovery(
        dir: &Path,
        identity: &str,
        boot: &str,
        create: bool,
    ) -> io::Result<Self> {
        if !field(identity) || !field(boot) {
            return Err(invalid());
        }
        let builder = fs::DirBuilder::new();
        #[cfg(unix)]
        let mut builder = builder;
        #[cfg(unix)]
        builder.mode(0o700);
        if let Err(e) = builder.create(dir) {
            if e.kind() != io::ErrorKind::AlreadyExists {
                return Err(e);
            }
        }
        if !fs::symlink_metadata(dir)?.is_dir() {
            return Err(invalid());
        }
        #[cfg(unix)]
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(dir.join("lock"))?;
        lock.try_lock().map_err(io::Error::from)?;
        let mut store = Self {
            dir: dir.into(),
            identity: identity.into(),
            boot: boot.into(),
            _lock: lock,
            baseline: Vec::new(),
            baseline_blocked: false,
            supplemented: false,
        };
        match store.load(Kind::Baseline) {
            Ok(Some((_, entries))) => store.baseline = entries,
            Ok(None)
                if create
                    && [
                        "profile",
                        "charge",
                        "initialized",
                        "supplement",
                        "extended",
                        "queue",
                        "policy",
                        "boot",
                    ]
                    .iter()
                    .all(|name| matches!(dir.join(name).try_exists(), Ok(false))) => {}
            _ => store.baseline_blocked = true,
        }
        match store.load(Kind::Supplement) {
            Ok(Some((_, entries))) if !store.baseline.is_empty() => {
                let paths: HashSet<_> = store.baseline.iter().map(|e| &e.path).collect();
                if entries.iter().any(|e| paths.contains(&e.path)) {
                    store.baseline_blocked = true;
                }
                store.baseline.extend(entries);
                store.supplemented = true;
            }
            Ok(None)
                if ["extended", "boot", "queue", "policy"]
                    .iter()
                    .all(|name| matches!(dir.join(name).try_exists(), Ok(false))) => {}
            _ => store.baseline_blocked = true,
        }
        Ok(store)
    }
    pub fn has_supplement(&self) -> bool {
        self.supplemented
    }
    pub fn supplement(&mut self, discover: impl FnOnce() -> Vec<Entry>) -> io::Result<()> {
        if self.baseline_blocked || self.baseline.is_empty() {
            return Err(invalid());
        }
        if !self.supplemented {
            let paths: HashSet<_> = self.baseline.iter().map(|e| &e.path).collect();
            let extra: Vec<_> = discover()
                .into_iter()
                .filter(|e| !paths.contains(&e.path))
                .collect();
            self.save(Kind::Supplement, &extra)?;
            self.baseline.extend(extra);
            self.supplemented = true;
        }
        if !self.dir.join("extended").try_exists()? {
            self.publish("extended", b"1\n")?;
        }
        Ok(())
    }
    pub fn initialize(&mut self, discover: impl FnOnce() -> Vec<Entry>) -> io::Result<()> {
        if self.baseline_blocked {
            return Err(invalid());
        }
        if self.baseline.is_empty() {
            let entries = discover();
            self.save(Kind::Baseline, &entries)?;
            self.baseline = entries;
        }
        if !self.dir.join("initialized").try_exists()? {
            self.publish("initialized", b"1\n")?;
        }
        Ok(())
    }
    fn sync(&self) -> io::Result<()> {
        #[cfg(unix)]
        File::open(&self.dir)?.sync_all()?;
        Ok(())
    }
    pub fn publish(&self, name: &str, bytes: &[u8]) -> io::Result<()> {
        let temp = self.dir.join("pending.tmp");
        if temp.try_exists()? {
            fs::remove_file(&temp)?;
        }
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        options.mode(0o600);
        let mut file = options.open(&temp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(temp, self.dir.join(name))?;
        self.sync()
    }
    pub fn save(&self, kind: Kind, entries: &[Entry]) -> io::Result<()> {
        self.save_record(kind, entries, false)
    }
    pub fn batch(&self, kind: Kind, entries: &[Entry]) -> io::Result<File> {
        if matches!(kind, Kind::Baseline | Kind::Supplement) || entries.is_empty() {
            return Err(invalid());
        }
        self.save_record(kind, entries, true)?;
        OpenOptions::new()
            .append(true)
            .open(self.dir.join(kind.name()))
    }
    fn save_record(&self, kind: Kind, entries: &[Entry], batch: bool) -> io::Result<()> {
        let file = self.dir.join(kind.name());
        if kind == Kind::Baseline && (file.try_exists()? || entries.is_empty()) {
            return Err(invalid());
        }
        if kind == Kind::Supplement && file.try_exists()? {
            return Err(invalid());
        }
        if entries.is_empty() && kind != Kind::Supplement {
            if file.try_exists()? {
                fs::remove_file(file)?;
            }
            return self.sync();
        }
        let mut data = format!("LT1\t{}\t{}\t{}\n", kind.name(), self.identity, self.boot);
        let mut seen = HashSet::new();
        for e in entries {
            if !e.valid(kind) || !seen.insert(e.key()) {
                return Err(invalid());
            }
            data.push_str(&format!(
                "{:?}\t{}\t{}\t{}\t{}\t{}\n",
                e.op, e.path, e.mode, e.value, e.applied, e.guard
            ));
        }
        // Only same-boot recovery replays progress. Each attempted action appends
        // one byte to the open journal without a per-node fsync or rewrite.
        if batch {
            data.push_str("@attempts\n");
        }
        self.publish(
            kind.name(),
            format!("{:016x}\n{}", checksum(&data), data).as_bytes(),
        )
    }
    pub fn session(&self, kind: Kind) -> io::Result<Vec<Entry>> {
        if matches!(kind, Kind::Baseline | Kind::Supplement) {
            return Err(invalid());
        }
        let Some((boot, entries)) = self.read_record(kind, true)? else {
            return Ok(Vec::new());
        };
        if boot == self.boot {
            if entries.is_empty() {
                self.save(kind, &[])?;
            }
            return Ok(entries);
        }
        fs::rename(
            self.dir.join(kind.name()),
            self.dir.join(format!("{}.expired", kind.name())),
        )?;
        self.sync()?;
        Ok(Vec::new())
    }
    pub fn load(&self, kind: Kind) -> io::Result<Option<(String, Vec<Entry>)>> {
        self.read_record(kind, false)
    }
    fn read_record(
        &self,
        kind: Kind,
        attempted_only: bool,
    ) -> io::Result<Option<(String, Vec<Entry>)>> {
        let file = self.dir.join(kind.name());
        match fs::symlink_metadata(&file) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Ok(m) if m.is_file() => {}
            _ => return Err(invalid()),
        }
        let raw = fs::read_to_string(file)?;
        let (sum, data) = raw.split_once('\n').ok_or_else(invalid)?;
        let (data, progress) = data
            .split_once("\n@attempts\n")
            .map_or((data, ""), |(head, tail)| (&data[..head.len() + 11], tail));
        if sum != format!("{:016x}", checksum(data)) {
            return Err(invalid());
        }
        let batch = data.ends_with("\n@attempts\n");
        if batch && matches!(kind, Kind::Baseline | Kind::Supplement) {
            return Err(invalid());
        }
        let data = if batch {
            data.strip_suffix("@attempts\n").ok_or_else(invalid)?
        } else {
            data
        };
        let mut lines = data.lines();
        let prefix = format!("LT1\t{}\t{}\t", kind.name(), self.identity);
        let boot = lines
            .next()
            .and_then(|l| l.strip_prefix(&prefix))
            .filter(|s| field(s))
            .ok_or_else(invalid)?;
        let mut seen = HashSet::new();
        let mut entries = Vec::new();
        for line in lines {
            let parts: Vec<_> = line.split('\t').collect();
            let [op, path, mode, value, applied, guard] = parts.as_slice() else {
                return Err(invalid());
            };
            let op = match *op {
                "Vendor" => Op::Vendor,
                "Joyose" => Op::Joyose,
                "Node" => Op::Node,
                "Report" => Op::Report,
                "Command" => Op::Command,
                "Mode" => Op::Mode,
                "Service" => Op::Service,
                "Override" => Op::Override,
                "Hal" => Op::Hal,
                "Spoof" => Op::Spoof,
                "Charge" => Op::Charge,
                _ => return Err(invalid()),
            };
            let mut e = Entry::new(
                op,
                path,
                value,
                mode.parse().map_err(|_| invalid())?,
                applied,
            );
            e.guard = guard.to_string();
            if !e.valid(kind) || !seen.insert((e.key().0.to_owned(), e.key().1.to_owned())) {
                return Err(invalid());
            }
            entries.push(e);
        }
        if entries.is_empty() && kind != Kind::Supplement {
            return Err(invalid());
        }
        if batch {
            let mut attempted = Vec::new();
            for b in progress.bytes() {
                match b {
                    b'+' | b's' if attempted.len() < entries.len() => attempted.push(b == b'+'),
                    b'-' => {
                        *attempted
                            .iter_mut()
                            .rev()
                            .find(|v| **v)
                            .ok_or_else(invalid)? = false
                    }
                    _ => return Err(invalid()),
                }
            }
            if attempted_only {
                entries = entries
                    .into_iter()
                    .zip(attempted)
                    .filter_map(|(e, yes)| yes.then_some(e))
                    .collect();
            }
        }
        Ok(Some((boot.into(), entries)))
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    pub fn dir(name: &str) -> PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "lt-{name}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        dir
    }
    pub fn sample() -> Entry {
        Entry::new(Op::Node, "/proc/sys/kernel/sched_boost", "37", 0o440, "0")
    }
    #[test]
    fn supplement_once() {
        let root = dir("supplement");
        let mut s = Store::open(&root, "id", "a", true).unwrap();
        s.initialize(|| vec![sample()]).unwrap();
        let orig = fs::read(root.join("baseline")).unwrap();
        let mut scans = 0;
        for _ in 0..2 {
            s.supplement(|| {
                scans += 1;
                vec![sample()]
            })
            .unwrap();
        }
        assert_eq!(scans, 1);
        assert_eq!(orig, fs::read(root.join("baseline")).unwrap());
        drop(s);
        let mut s = Store::open(&root, "id", "b", true).unwrap();
        s.supplement(|| panic!()).unwrap();
        drop(s);
        fs::write(root.join("supplement"), "bad").unwrap();
        assert!(Store::open(&root, "id", "b", true).is_err());
        fs::remove_file(root.join("supplement")).unwrap();
        assert!(Store::open(&root, "id", "b", true).is_err());
        fs::remove_file(root.join("extended")).unwrap();
        for name in ["boot", "queue", "policy"] {
            fs::write(root.join(name), "b").unwrap();
            assert!(Store::open(&root, "id", "b", true).is_err());
            fs::remove_file(root.join(name)).unwrap();
        }
    }
    #[test]
    fn crash_before_first_change_does_not_replay_plan() {
        let path = dir("no-attempts");
        let mut s = Store::open(&path, "id", "boot", true).unwrap();
        s.initialize(|| vec![sample()]).unwrap();
        drop(s.batch(Kind::Profile, &[sample()]).unwrap());
        assert!(s.session(Kind::Profile).unwrap().is_empty());
        assert!(!path.join("profile").exists());
    }
    #[test]
    fn once_per_process() {
        let path = dir("once");
        assert!(Store::open(&path, "id", "boot", false).is_err());
        let mut created = 0;
        for boot in ["boot", "next"] {
            let mut s = Store::open(&path, "id", boot, true).unwrap();
            s.initialize(|| {
                created += 1;
                vec![sample()]
            })
            .unwrap();
            if boot == "next" {
                fs::remove_file(path.join("baseline")).unwrap();
                for _ in 0..100 {
                    assert_eq!(s.baseline[0].value, "37");
                }
            }
        }
        assert_eq!(created, 1);
    }
    #[test]
    fn corrupt_or_mismatched() {
        let path = dir("bad");
        let mut s = Store::open(&path, "id", "boot", true).unwrap();
        s.initialize(|| vec![sample()]).unwrap();
        assert!(Store::open(&path, "id", "boot", true).is_err());
        assert!(s.save(Kind::Baseline, &[sample()]).is_err());
        drop(s);
        let file = path.join("baseline");
        let data = fs::read(&file).unwrap();
        for (id, original) in [
            ("other", data.as_slice()),
            ("id", &data[..data.len() - 2]),
            ("id", b"".as_slice()),
        ] {
            fs::write(&file, original).unwrap();
            assert!(Store::open(&path, id, "boot", true).is_err());
            assert_eq!(fs::read(&file).unwrap(), original);
        }
    }
    #[test]
    fn journal_is_atomic_and_prevents_rebaseline() {
        let path = dir("journal");
        let mut s = Store::open(&path, "id", "boot", true).unwrap();
        s.initialize(|| vec![sample()]).unwrap();
        s.save(Kind::Profile, &[sample()]).unwrap();
        let mut bad = sample();
        bad.path = "/sys/../data/test".into();
        assert!(s.save(Kind::Profile, &[bad]).is_err());
        assert!(s.save(Kind::Profile, &[sample(), sample()]).is_err());
        assert_eq!(s.load(Kind::Profile).unwrap().unwrap().1, vec![sample()]);
        drop(s);
        fs::remove_file(path.join("baseline")).unwrap();
        assert!(Store::open(&path, "id", "boot", true).is_err());
    }
}

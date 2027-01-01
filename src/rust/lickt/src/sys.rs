use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub struct Env {
    root: PathBuf,
    fake: bool,
    calls: RefCell<Vec<String>>,
    replies: HashMap<String, String>,
}

impl Env {
    pub fn real() -> Self {
        Env {
            root: "/".into(),
            fake: false,
            calls: Default::default(),
            replies: Default::default(),
        }
    }

    #[cfg(test)]
    pub fn fake(root: PathBuf) -> Self {
        Env {
            root,
            fake: true,
            ..Env::real()
        }
    }

    #[cfg(test)]
    pub fn reply(mut self, cmd: &str, out: &str) -> Self {
        self.replies.insert(cmd.into(), out.into());
        self
    }

    #[cfg(test)]
    pub fn calls(&self) -> Vec<String> {
        self.calls.borrow().clone()
    }

    pub fn path(&self, p: &str) -> PathBuf {
        self.root.join(p.trim_start_matches('/'))
    }

    pub fn create_parent(&self, p: &str) {
        if let Some(parent) = self.path(p).parent() {
            let _ = fs::create_dir_all(parent);
        }
    }

    pub fn read(&self, p: &str) -> Option<String> {
        fs::read_to_string(self.path(p))
            .ok()
            .map(|s| s.trim_end().to_string())
    }

    /// Writes only to existing nodes. A read-only node is opened up for the write.
    pub fn write(&self, p: &str, value: &str) {
        let full = self.path(p);
        let Ok(meta) = fs::metadata(&full) else {
            return;
        };
        if !meta.is_file() {
            return;
        }
        if meta.permissions().mode() & 0o200 == 0 {
            self.chmod(p, (meta.permissions().mode() & 0o777) | 0o200);
        }
        let _ = fs::write(full, value);
    }

    pub fn mode(&self, p: &str) -> Option<u32> {
        fs::metadata(self.path(p))
            .ok()
            .map(|m| m.permissions().mode() & 0o777)
    }

    pub fn chmod(&self, p: &str, mode: u32) {
        let _ = fs::set_permissions(self.path(p), fs::Permissions::from_mode(mode));
    }

    pub fn run(&self, cmd: &str, args: &[&str]) -> String {
        if self.fake {
            let line = format!("{cmd} {}", args.join(" "));
            let out = self.replies.get(&line).cloned().unwrap_or_default();
            self.calls.borrow_mut().push(line);
            return out;
        }
        Command::new(cmd)
            .args(args)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim_end().to_string())
            .unwrap_or_default()
    }

    /// Expands `*` inside path segments and returns paths that exist.
    pub fn glob(&self, pattern: &str) -> Vec<String> {
        let mut found = vec![String::new()];
        for seg in pattern.split('/').filter(|s| !s.is_empty()) {
            let mut next = Vec::new();
            for base in &found {
                match seg.split_once('*') {
                    None => next.push(format!("{base}/{seg}")),
                    Some((pre, post)) => {
                        let Ok(dir) = fs::read_dir(self.path(base)) else {
                            continue;
                        };
                        for name in dir
                            .flatten()
                            .filter_map(|e| e.file_name().into_string().ok())
                        {
                            if name.len() >= pre.len() + post.len()
                                && name.starts_with(pre)
                                && name.ends_with(post)
                            {
                                next.push(format!("{base}/{name}"));
                            }
                        }
                    }
                }
            }
            found = next;
        }
        found.retain(|p| self.path(p).exists());
        found.sort();
        found
    }

    /// Regular files under `dir` whose name passes `keep`. Symlinks are not followed.
    pub fn walk(&self, dir: &str, keep: &dyn Fn(&str) -> bool) -> Vec<String> {
        let mut out = Vec::new();
        let mut stack = vec![dir.trim_end_matches('/').to_string()];
        while let Some(cur) = stack.pop() {
            let Ok(entries) = fs::read_dir(self.path(&cur)) else {
                continue;
            };
            for e in entries.flatten() {
                let (Ok(kind), Ok(name)) = (e.file_type(), e.file_name().into_string()) else {
                    continue;
                };
                let path = format!("{cur}/{name}");
                if kind.is_dir() {
                    stack.push(path);
                } else if kind.is_file() && keep(&name) {
                    out.push(path);
                }
            }
        }
        out.sort();
        out
    }

    /// Mount count per mount point, from a single read of mountinfo.
    fn mounts(&self) -> HashMap<String, usize> {
        let mut count = HashMap::new();
        let info = self.read("/proc/self/mountinfo").unwrap_or_default();
        for point in info.lines().filter_map(|l| l.split(' ').nth(4)) {
            *count.entry(point.to_string()).or_insert(0) += 1;
        }
        count
    }

    /// mountinfo lists resolved paths, and /vendor is a symlink on some devices.
    fn resolved(&self, p: &str) -> String {
        let full = self.path(p);
        fs::canonicalize(&full)
            .unwrap_or(full)
            .display()
            .to_string()
    }

    #[cfg(test)]
    pub fn mount_depth(&self, p: &str) -> usize {
        self.mounts().get(&self.resolved(p)).copied().unwrap_or(0)
    }

    /// Bind-mounts `source` over each target that is not mounted yet.
    pub fn bind_all(&self, source: &Path, targets: &[String]) {
        let mounted = self.mounts();
        for target in targets.iter().map(|t| self.resolved(t)) {
            if mounted.contains_key(&target) {
                continue;
            }
            if self.fake {
                self.run("mount", &["--bind", &source.display().to_string(), &target]);
            } else {
                kernel::bind(source, &target);
            }
        }
    }

    /// Removes every mount stacked on each target.
    pub fn unbind_all(&self, targets: &[String]) {
        let mounted = self.mounts();
        for target in targets.iter().map(|t| self.resolved(t)) {
            for _ in 0..mounted.get(&target).copied().unwrap_or(0) {
                if self.fake {
                    self.run("umount", &[&target]);
                } else {
                    kernel::unbind(&target);
                }
            }
        }
    }
}

/// Direct syscalls: spawning `mount` once per thermal file is slow.
mod kernel {
    use std::ffi::{c_char, c_int, c_ulong, c_void, CString};
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;
    use std::ptr::null;

    const MS_BIND: c_ulong = 4096;

    extern "C" {
        fn mount(
            src: *const c_char,
            dst: *const c_char,
            fs: *const c_char,
            flags: c_ulong,
            data: *const c_void,
        ) -> c_int;
        fn umount(target: *const c_char) -> c_int;
    }

    pub fn bind(source: &Path, target: &str) {
        let (Ok(src), Ok(dst)) = (
            CString::new(source.as_os_str().as_bytes()),
            CString::new(target),
        ) else {
            return;
        };
        // SAFETY: both pointers are NUL-terminated strings that outlive the call.
        unsafe { mount(src.as_ptr(), dst.as_ptr(), null(), MS_BIND, null()) };
    }

    pub fn unbind(target: &str) {
        let Ok(dst) = CString::new(target) else {
            return;
        };
        // SAFETY: the pointer is a NUL-terminated string that outlives the call.
        unsafe { umount(dst.as_ptr()) };
    }
}

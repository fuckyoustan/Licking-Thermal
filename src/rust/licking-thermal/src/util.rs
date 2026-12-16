use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::Duration;

pub const MODPATH: &str = "/data/adb/modules/LickingT";
pub const LOG_FILE: &str = "/data/adb/modules/LickingT/LickT.log";

static CURRENT_TAG: OnceLock<Mutex<String>> = OnceLock::new();

fn tag_cell() -> &'static Mutex<String> {
    CURRENT_TAG.get_or_init(|| Mutex::new("service".to_string()))
}

/// Set the tag used by every following log line ("service", "aggressive", ...).
pub fn set_tag(tag: &str) {
    if let Ok(mut guard) = tag_cell().lock() {
        *guard = tag.to_string();
    }
}

fn current_tag() -> String {
    tag_cell()
        .lock()
        .map(|g| g.clone())
        .unwrap_or_else(|_| "service".to_string())
}

pub fn log(level: &str, msg: &str) {
    let line = format!(
        "[{}] [{}] [{}] {}\n",
        timestamp(),
        current_tag(),
        level,
        msg
    );
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(LOG_FILE) {
        let _ = f.write_all(line.as_bytes());
    }
}

fn timestamp() -> String {
    match Command::new("date").arg("+%m-%d %H:%M:%S").output() {
        Ok(o) if o.status.success() => {
            let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
            if s.is_empty() {
                "00-00 00:00:00".to_string()
            } else {
                s
            }
        }
        _ => "00-00 00:00:00".to_string(),
    }
}

pub fn sleep(secs: u64) {
    thread::sleep(Duration::from_secs(secs));
}

pub fn exists<P: AsRef<Path>>(p: P) -> bool {
    p.as_ref().exists()
}

pub fn is_file<P: AsRef<Path>>(p: P) -> bool {
    p.as_ref().is_file()
}

pub fn is_dir<P: AsRef<Path>>(p: P) -> bool {
    p.as_ref().is_dir()
}

pub fn read_raw<P: AsRef<Path>>(p: P) -> String {
    fs::read_to_string(p.as_ref()).unwrap_or_default()
}

pub fn read_trim<P: AsRef<Path>>(p: P) -> String {
    read_raw(p).trim().to_string()
}

fn preview(content: &[u8]) -> String {
    let text = String::from_utf8_lossy(content);
    let flat = text.replace('\n', "\\n");
    if flat.chars().count() > 80 {
        format!("{}...", flat.chars().take(80).collect::<String>())
    } else {
        flat
    }
}

fn display_cmd(cmd: &str, args: &[&str]) -> String {
    let mut out = cmd.to_string();
    for arg in args {
        out.push(' ');
        out.push_str(arg);
    }
    out
}

pub fn set_mode<P: AsRef<Path>>(p: P, mode: u32) {
    let path = p.as_ref();
    match fs::set_permissions(path, fs::Permissions::from_mode(mode)) {
        Ok(_) => log("INFO", &format!("chmod {:o} {}", mode, path.display())),
        Err(e) => log(
            "ERROR",
            &format!("chmod {:o} {} failed: {}", mode, path.display(), e),
        ),
    }
}

pub fn add_write_bit<P: AsRef<Path>>(p: P) {
    if let Ok(md) = fs::metadata(p.as_ref()) {
        let mode = md.permissions().mode() | 0o200;
        set_mode(p, mode);
    }
}

/// printf '%s' "$val" > "$p"  (no trailing newline, only if regular file exists)
pub fn put<P: AsRef<Path>>(p: P, val: &str) {
    let path = p.as_ref();
    if !path.is_file() {
        log(
            "WARNING",
            &format!("write {} = '{}' skipped: file not found", path.display(), val),
        );
        return;
    }
    match fs::write(path, val) {
        Ok(_) => log("INFO", &format!("write {} = '{}'", path.display(), val)),
        Err(e) => log(
            "ERROR",
            &format!("write {} = '{}' failed: {}", path.display(), val, e),
        ),
    }
}

/// echo "$val" > "$p"  (trailing newline, only if regular file exists)
pub fn echo<P: AsRef<Path>>(p: P, val: &str) {
    let path = p.as_ref();
    if !path.is_file() {
        log(
            "WARNING",
            &format!("echo {} = '{}' skipped: file not found", path.display(), val),
        );
        return;
    }
    match fs::write(path, format!("{}\n", val)) {
        Ok(_) => log("INFO", &format!("echo {} = '{}'", path.display(), val)),
        Err(e) => log(
            "ERROR",
            &format!("echo {} = '{}' failed: {}", path.display(), val, e),
        ),
    }
}

/// Miyabi mode used by aggressive/amature: chmod 644 then write (no newline)
pub fn put644<P: AsRef<Path>>(p: P, val: &str) {
    let path = p.as_ref();
    if !path.is_file() {
        log(
            "WARNING",
            &format!("put644 {} = '{}' skipped: file not found", path.display(), val),
        );
        return;
    }
    set_mode(path, 0o644);
    match fs::write(path, val) {
        Ok(_) => log("INFO", &format!("write {} = '{}'", path.display(), val)),
        Err(e) => log(
            "ERROR",
            &format!("write {} = '{}' failed: {}", path.display(), val, e),
        ),
    }
}

/// Miyabi mode used by balance: write (no newline) then chmod 444
pub fn put444<P: AsRef<Path>>(p: P, val: &str) {
    let path = p.as_ref();
    if !path.is_file() {
        log(
            "WARNING",
            &format!("put444 {} = '{}' skipped: file not found", path.display(), val),
        );
        return;
    }
    match fs::write(path, val) {
        Ok(_) => log("INFO", &format!("write {} = '{}'", path.display(), val)),
        Err(e) => log(
            "ERROR",
            &format!("write {} = '{}' failed: {}", path.display(), val, e),
        ),
    }
    set_mode(path, 0o444);
}

/// plain overwrite, creates the file if needed (state/config files)
pub fn write_file<P: AsRef<Path>>(p: P, content: impl AsRef<[u8]>) {
    let path = p.as_ref();
    let bytes = content.as_ref();
    match fs::write(path, bytes) {
        Ok(_) => log(
            "INFO",
            &format!(
                "writefile {} <- '{}' ({} bytes)",
                path.display(),
                preview(bytes),
                bytes.len()
            ),
        ),
        Err(e) => log(
            "ERROR",
            &format!("writefile {} failed: {}", path.display(), e),
        ),
    }
}

pub fn run(cmd: &str, args: &[&str]) -> bool {
    let display = display_cmd(cmd, args);
    match Command::new(cmd)
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
    {
        Ok(status) if status.success() => {
            log("INFO", &format!("exec ok: {}", display));
            true
        }
        Ok(status) => {
            let code = status
                .code()
                .map(|c| c.to_string())
                .unwrap_or_else(|| "signal".to_string());
            log("ERROR", &format!("exec failed (exit {}): {}", code, display));
            false
        }
        Err(e) => {
            log("ERROR", &format!("exec error: {}: {}", display, e));
            false
        }
    }
}

pub fn run_out(cmd: &str, args: &[&str]) -> String {
    match Command::new(cmd).args(args).output() {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).to_string(),
        Ok(o) => {
            let code = o
                .status
                .code()
                .map(|c| c.to_string())
                .unwrap_or_else(|| "signal".to_string());
            log(
                "ERROR",
                &format!("exec failed (exit {}): {}", code, display_cmd(cmd, args)),
            );
            String::from_utf8_lossy(&o.stdout).to_string()
        }
        Err(e) => {
            log(
                "ERROR",
                &format!("exec error: {}: {}", display_cmd(cmd, args), e),
            );
            String::new()
        }
    }
}

/// Recursively collect regular files below `root` that match `pred`.
/// Symlinks are skipped, mirroring `find -type f`.
pub fn collect_files<F: Fn(&Path) -> bool>(root: &str, pred: &F, out: &mut Vec<PathBuf>) {
    let root_path = Path::new(root);
    if let Ok(md) = fs::symlink_metadata(root_path) {
        if md.file_type().is_symlink() {
            return;
        }
    }
    walk(root_path, pred, out);
}

fn walk<F: Fn(&Path) -> bool>(dir: &Path, pred: &F, out: &mut Vec<PathBuf>) {
    let rd = match fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return,
    };
    for entry in rd.flatten() {
        let ft = match entry.file_type() {
            Ok(t) => t,
            Err(_) => continue,
        };
        let path = entry.path();
        if ft.is_dir() {
            walk(&path, pred, out);
        } else if ft.is_file() && pred(&path) {
            out.push(path);
        }
    }
}

/// Depth-first search for the first directory below `root` where
/// `dir.file_name() == name` and `dir.parent().file_name() == parent`.
pub fn find_nested_dir(root: &str, parent: &str, name: &str) -> Option<PathBuf> {
    fn dfs(dir: &Path, parent: &str, name: &str, depth: usize) -> Option<PathBuf> {
        if depth > 12 {
            return None;
        }
        let rd = fs::read_dir(dir).ok()?;
        for entry in rd.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let fname = entry.file_name().to_string_lossy().to_string();
            if fname == name {
                if let Some(p) = path.parent() {
                    if p.file_name()
                        .map(|n| n.to_string_lossy() == parent)
                        .unwrap_or(false)
                    {
                        return Some(path);
                    }
                }
            }
            if let Some(found) = dfs(&path, parent, name, depth + 1) {
                return Some(found);
            }
        }
        None
    }
    dfs(Path::new(root), parent, name, 0)
}

pub fn dedupe(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut out = Vec::with_capacity(paths.len());
    for p in paths {
        let key = fs::canonicalize(&p).unwrap_or_else(|_| p.clone());
        if seen.insert(key) {
            out.push(p);
        }
    }
    out
}

pub fn sorted_entries(dir: &str) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = fs::read_dir(dir)
        .map(|rd| rd.flatten().map(|e| e.path()).collect())
        .unwrap_or_default();
    out.sort();
    out
}

pub fn is_alive(pid: &str) -> bool {
    Command::new("kill")
        .args(["-0", pid])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

use crate::recovery::{Entry, Op};
use std::path::PathBuf;
const GPU: &str = "/proc/gpufreq/gpufreq_power_limited";
const PPM: &str = "/proc/ppm/policy_status";
const ROOT: &str = "/proc/driver/thermal/";
const KEYS: [&str; 5] = [
    "ignore_batt_oc",
    "ignore_batt_percent",
    "ignore_low_batt",
    "ignore_thermal_protect",
    "ignore_pbm_limited",
];
const ZONES: [(&str, &str, u32); 9] = [
    ("tzcpu", "mtktscpu-sysrst", 200),
    ("tzpmic", "mtktspmic-sysrst", 1000),
    ("tzbattery", "mtktsbattery-sysrst", 1000),
    ("tzpa", "mtk-cl-kshutdown00", 2000),
    ("tzcharger", "mtktscharger-sysrst", 2000),
    ("tzwmt", "mtktswmt-sysrst", 1000),
    ("tzbts", "mtktsAP-sysrst", 1000),
    ("tzbtsnrpa", "mtk-cl-kshutdown01", 1000),
    ("tzbtspa", "mtk-cl-kshutdown02", 1000),
];
pub fn files() -> Vec<PathBuf> {
    let mut paths = vec![GPU.into(), PPM.into()];
    if std::path::Path::new(ROOT).join("tzcpu").is_file() {
        paths.extend(ZONES.map(|(name, _, _)| PathBuf::from(ROOT).join(name)));
    }
    paths
}
pub fn known(p: &str) -> bool {
    matches!(p, GPU | PPM) || ZONES.iter().any(|z| p.strip_prefix(ROOT) == Some(z.0))
}
pub fn encode(s: &str) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    for c in s.bytes() {
        write!(out, "{c:02x}").unwrap();
    }
    out
}
pub fn decode(s: &str) -> Option<String> {
    if !s.is_ascii() || !s.len().is_multiple_of(2) {
        return None;
    }
    String::from_utf8(
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16))
            .collect::<Result<_, _>>()
            .ok()?,
    )
    .ok()
}
fn zone(raw: &str) -> Option<String> {
    let tokens: Vec<_> = raw.split_whitespace().collect();
    if tokens.len() != 32
        || tokens[0].parse::<u8>().ok()? > 10
        || tokens[31].parse::<u32>().is_err()
    {
        return None;
    }
    for trip in tokens[1..31].as_chunks::<3>().0 {
        trip[0].parse::<i32>().ok()?;
        if trip[1].parse::<u8>().ok()? > 3
            || trip[2].len() > 19
            || !trip[2]
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        {
            return None;
        }
    }
    Some(tokens.join(" "))
}
fn flag(raw: &str, key: &str) -> Option<u8> {
    let mut found = None;
    for line in raw.lines() {
        let mut parts = line
            .split(|c: char| c.is_whitespace() || "[]:=,".contains(c))
            .filter(|s| !s.is_empty());
        if parts.next() != Some(key) {
            continue;
        }
        if found.is_some() {
            return None;
        }
        let rest: Vec<_> = parts.collect();
        let value = match rest.as_slice() {
            [v] => v,
            [name, v] if name.starts_with("PPM_POLICY_") => v,
            _ => return None,
        };
        found = Some(match *value {
            "1" | "enabled" => 1,
            "0" | "disabled" => 0,
            _ => return None,
        });
    }
    found
}
pub fn commands(path: &str, raw: &str, aggressive: bool) -> Vec<Entry> {
    if matches!(path, GPU | PPM) {
        let keys = if path == GPU {
            KEYS
        } else {
            ["2", "3", "4", "6", "7"]
        };
        return keys
            .iter()
            .map(|key| {
                let old = flag(raw, key)?;
                Some(Entry::new(
                    Op::Command,
                    path,
                    &format!("{key} {old}"),
                    0,
                    &format!("{key} {}", u8::from(path == GPU)),
                ))
            })
            .collect::<Option<Vec<_>>>()
            .unwrap_or_default();
    }
    let Some((_, sensor, delay)) = ZONES
        .into_iter()
        .find(|z| path.strip_prefix(ROOT) == Some(z.0))
    else {
        return vec![];
    };
    let Some(old) = zone(raw) else { return vec![] };
    let limit = if aggressive { 125000 } else { 120000 };
    vec![Entry::new(
        Op::Command,
        path,
        &old,
        0,
        &format!("1 {limit} 0 {sensor} {}{delay}", "0 0 no-cooler ".repeat(9)),
    )]
}
pub fn current(e: &Entry, raw: &str) -> Option<String> {
    if matches!(e.path.as_str(), GPU | PPM) {
        let key = e.value.split_once(' ')?.0;
        Some(format!("{key} {}", flag(raw, key)?))
    } else {
        zone(raw)
    }
}
pub fn valid(e: &Entry) -> bool {
    if e.op == Op::Report {
        return known(&e.path) && decode(&e.value).is_some();
    }
    if matches!(e.path.as_str(), GPU | PPM) {
        let Some((key, old)) = e.value.split_once(' ') else {
            return false;
        };
        return matches!(old, "0" | "1")
            && if e.path == GPU {
                KEYS.contains(&key) && e.applied == format!("{key} 1")
            } else {
                matches!(key, "2" | "3" | "4" | "6" | "7") && e.applied == format!("{key} 0")
            };
    }
    [true, false].into_iter().any(|a| {
        commands(&e.path, &e.value, a)
            .iter()
            .any(|x| x.value == e.value && x.applied == e.applied)
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mtk_reports() {
        let raw = KEYS
            .iter()
            .map(|k| format!("{k}\t= 0\n"))
            .collect::<String>();
        assert_eq!(decode(&encode(&raw)).unwrap(), raw);
        let gpu = commands(GPU, &raw, true);
        assert_eq!(gpu.len(), 5);
        assert_eq!(gpu[0].applied, "ignore_batt_oc 1");
        assert!(commands(GPU, &format!("{raw}ignore_batt_oc = 1"), false).is_empty());
        assert!(commands(GPU, "unknown", true).is_empty());
        let ppm = commands(PPM, "2 1\n3 0\n4 1\n6 0\n7 1", true);
        assert_eq!(
            ppm.iter().map(|e| e.applied.as_str()).collect::<Vec<_>>(),
            ["2 0", "3 0", "4 0", "6 0", "7 0"]
        );
        assert_eq!(ZONES.len(), 9);
        let original = format!("1 90000 0 sensor {}1000", "0 0 no-cooler ".repeat(9));
        for (name, sensor, delay) in ZONES {
            for (aggressive, limit) in [(true, 125000), (false, 120000)] {
                let e = commands(&format!("{ROOT}{name}"), &original, aggressive).remove(0);
                assert_eq!(e.value, original);
                assert_eq!(
                    e.applied,
                    format!("1 {limit} 0 {sensor} {}{delay}", "0 0 no-cooler ".repeat(9))
                );
            }
        }
    }
    #[test]
    fn interrupted_keys_only_replay_uncancelled_attempts() {
        use crate::recovery::{
            tests::{dir, sample},
            Kind, Store,
        };
        use std::io::Write;
        let commands = commands(PPM, "2 1\n3 1\n4 1\n6 1\n7 1", true);
        for n in 1..=commands.len() {
            for cancelled in 0..=n {
                let root = dir("partial-ppm");
                let mut s = Store::open(&root, "id", "boot", true).unwrap();
                s.initialize(|| vec![sample()]).unwrap();
                let mut journal = s.batch(Kind::Profile, &commands).unwrap();
                journal
                    .write_all(format!("{}{}", "+".repeat(n), "-".repeat(cancelled)).as_bytes())
                    .unwrap();
                drop(journal);
                drop(s);
                let reopened = Store::open(&root, "id", "boot", false).unwrap();
                assert_eq!(
                    reopened.session(Kind::Profile).unwrap(),
                    commands[..n - cancelled]
                );
            }
        }
    }
    #[test]
    fn partial_keys() {
        let root = crate::recovery::tests::dir("keys");
        let mut s = crate::recovery::Store::open(&root, "id", "boot", true).unwrap();
        s.initialize(|| vec![crate::recovery::tests::sample()])
            .unwrap();
        let mut tried = vec![];
        let mut undone = vec![];
        let mut pending = vec![];
        let entries = commands(PPM, "2 1\n3 1\n4 1\n6 1\n7 1", true);
        assert!(!crate::balance::run_batch(
            &s,
            crate::recovery::Kind::Profile,
            &mut pending,
            entries,
            |e| {
                tried.push(e.value.clone());
                tried.len() != 2
            },
            |e| {
                undone.push(e.value.clone());
                true
            }
        ));
        assert_eq!(tried.len(), 2);
        undone.reverse();
        assert_eq!(undone, tried);
        assert!(s
            .session(crate::recovery::Kind::Profile)
            .unwrap()
            .is_empty());
    }
}

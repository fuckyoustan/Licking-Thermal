#[cfg(test)]
mod node_tests {
    use super::*;
    use crate::recovery::tests::sample;
    #[test]
    fn save_before_apply_and_stop_at_failure(){
        let dir=crate::recovery::tests::dir("apply");
        let mut s=Store::open(&dir,"id","boot",true).unwrap();
        let mut second=sample();second.path="/proc/ppm/enabled".into();
        s.initialize(||vec![sample(),second]).unwrap();
        let mut pending=Vec::new();
        assert!(!begin(&s,&mut pending,s.baseline.clone(),|_|{
            assert_eq!(s.load(Kind::Profile).unwrap().unwrap().1,s.baseline);false
        }));
        assert_eq!(pending,vec![sample()]);
        assert!(!begin(&s,&mut pending,vec![sample()],|_|panic!()));
    }
    struct Sim {
        value: String,
        mode: u32,
        writes: usize,
        fail: bool,
    }
    impl Nodes for Sim {
        fn mode(&self, _: &str) -> Option<u32> {
            Some(self.mode)
        }
        fn read(&self, _: &str) -> String {
            self.value.clone()
        }
        fn chmod(&mut self, _: &str, m: u32) -> bool {
            self.mode = m;
            true
        }
        fn write(&mut self, path: &str, v: &str) -> bool {
            self.writes += 1;
            if self.fail && path.ends_with("boost") {
                return false;
            }
            self.value = v.into();
            true
        }
    }
    #[test]
    fn restore_values_and_modes() {
        let mut io = Sim {
            value: "0".into(),
            mode: 0o440,
            fail: true,
            writes: 0,
        };
        let mut entries = vec![sample()];
        assert!(!restore_with(&mut entries, &mut io));
        assert_eq!(io.mode, 0o440);
        assert_eq!(io.value, "0");
        io.fail = false;
        assert!(restore_with(&mut entries, &mut io));
        assert_eq!((io.value.as_str(), io.mode), ("37", 0o440));
    }
    #[test]
    fn partial_restore() {
        let mut io = Sim {
            value: "0".into(),
            mode: 0o644,
            fail: true,
            writes: 0,
        };
        let mut other = sample();
        other.path = "second".into();
        other.value = "5".into();
        let mut entries = vec![sample(), other];
        assert!(!restore_with(&mut entries, &mut io));
        assert_eq!(entries, vec![sample()]);
        assert_eq!(io.value, "5");
        io.writes = 0;
        io.fail = false;
        assert!(restore_with(&mut entries, &mut io));
        assert_eq!(io.writes, 1);
    }
}

use crate::recovery::{Entry, Op, Store, Kind};
use std::fs;
use std::io::Write;

trait Nodes {
    fn mode(&self, path: &str) -> Option<u32>;
    fn read(&self, path: &str) -> String;
    fn chmod(&mut self, path: &str, mode: u32) -> bool;
    fn write(&mut self, path: &str, value: &str) -> bool;
}
pub fn begin(store:&Store,pending:&mut Vec<Entry>,entries:Vec<Entry>,mut apply:impl FnMut(&Entry)->bool)->bool {
    if !pending.is_empty() || entries.is_empty() || store.save(Kind::Profile,&entries).is_err(){return false;}
    for entry in entries {
        let ok=apply(&entry);
        pending.push(entry);
        if !ok{return false;}
    }
    true
}
struct System;
impl Nodes for System {
    fn mode(&self, path: &str) -> Option<u32> {
        node_mode(path)
    }
    fn read(&self, path: &str) -> String {
        read_trim(path)
    }
    fn chmod(&mut self, path: &str, mode: u32) -> bool {
        change_mode(path, mode)
    }
    fn write(&mut self, path: &str, value: &str) -> bool {
        fs::OpenOptions::new()
            .write(true)
            .open(path)
            .and_then(|mut f| f.write_all(format!("{value}\n").as_bytes()))
            .is_ok()
    }
}

fn update(io: &mut impl Nodes, e: &Entry, restore: bool) -> bool {
    let path = &e.path;
    let Some(mode) = io.mode(path) else {
        return false;
    };
    let value = if restore { &e.value } else { &e.applied };
    let final_mode = if !restore && (e.op == Op::Mode || e.guard == "kill") {
        0
    } else {
        e.mode
    };
    let mut ok = true;
    if e.op != Op::Mode && io.read(path) != *value {
        ok = (mode & 0o200 != 0 || io.chmod(path, mode | 0o200))
            && io.write(path, value)
            && io.read(path) == *value;
    }
    let want = if ok { final_mode } else { e.mode };
    let permissions =
        io.mode(path) == Some(want) || (io.chmod(path, want) && io.mode(path) == Some(want));
    ok && permissions
}
pub fn apply_node(e: &Entry) -> bool {
    update(&mut System, e, false)
}
pub fn restore_node(e: &Entry) -> bool {
    update(&mut System, e, true)
}
fn restore_with(entries: &mut Vec<Entry>, io: &mut impl Nodes) -> bool {
    let mut ok = true;
    entries.retain(|e| {
        if !matches!(e.op, Op::Node | Op::Mode) {
            return true;
        }
        let done = update(io, e, true);
        ok &= done;
        !done
    });
    ok
}
pub fn restore_nodes(entries: &mut Vec<Entry>) -> bool {
    restore_with(entries, &mut System)
}

use crate::chip::Caps;
use crate::ops::{self, Mode};
use crate::universal;
use crate::util::*;

#[cfg(test)]
mod tests {
    use super::{restore_result, restore_steps_succeeded};

    #[test]
    fn restore_steps_require_all_command_results() {
        assert!(restore_steps_succeeded(true, true, true));
        assert!(!restore_steps_succeeded(true, false, true));
    }

    #[test]
    fn optional_node_failures_do_not_invalidate_critical_restore() {
        assert!(restore_result(true, true));
        assert!(!restore_result(false, true));
    }
}

fn conf(key: &str) -> Option<String> {
    let text = fs::read_to_string(format!("{}/thermal.conf", MODPATH)).ok()?;
    for line in text.lines() {
        let line = line.trim();
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        if k.trim() == key {
            return Some(v.trim().trim_matches('"').trim_matches('\'').to_string());
        }
    }
    None
}

fn restore_steps_succeeded(hal: bool, thermal: bool, mqsas: bool) -> bool {
    hal && thermal && mqsas
}

fn restore_result(critical_steps_succeeded: bool, _optional_operations_failed: bool) -> bool {
    critical_steps_succeeded
}

fn main2(caps: &Caps, agghal: &str) -> bool {
    let _ = caps;
    let hal = if agghal == "1" {
        universal::hal_umount()
    } else {
        true
    };
    let thermal = if agghal == "1" {
        universal::init_thermal("start")
    } else {
        true
    };
    let mqsas = universal::mqsas("start");
    restore_steps_succeeded(hal, thermal, mqsas)
}

fn main1(caps: &Caps, zone: &str) {
    let mode = Mode::Balance;

    if zone == "0" {
        universal::alicea_fox();
        universal::hitomi_tanaka2();
    } else {
        universal::hitomi_tanaka1();
    }

    ops::mali(mode, caps, false);
    sleep(1);
    ops::workqueue(mode, false);
    ops::power_supply(mode, caps, false);
    ops::gpufreq_power_limited(mode, caps, false);
    ops::cpufreq(mode, caps, ["1", "0", "0", "1"]);
    sleep(1);
    ops::kgsl(mode, caps, false);
    ops::mtk_thermal_zones(mode, caps, "117", ops::TZ_COOLER_CPU_HEAVY);
    ops::msm_thermal(mode, caps, false);
    ops::ppm(mode, caps, false);
    ops::siskaeee(mode, caps, false);
}

pub fn run(caps: &Caps) -> bool {
    set_tag("balance");
    let failures_before = operation_failure_count();

    let mut zone = conf("ZONE").unwrap_or_default();
    let stored = read_trim(format!("{}/CurrentZoneState", MODPATH));
    if !stored.is_empty() {
        zone = stored;
    }
    let agghal = read_trim(format!("{}/CurrentAggHalState", MODPATH));
    log(
        "INFO",
        &format!(
            "Balance Mode: restoring (chip={}, zone='{}', agghal='{}')",
            caps.describe(),
            zone,
            agghal
        ),
    );

    let services_restored = main2(caps, &agghal);
    sleep(1);

    main1(caps, &zone);

    let optional_operations_failed = operation_failure_count() > failures_before;
    let restored = restore_result(services_restored, optional_operations_failed);
    if optional_operations_failed {
        log(
            "WARNING",
            "Balance Mode encountered optional node failures; continuing with critical restore result",
        );
    }
    if restored {
        log("SUCCESS", "Balance Mode execution completed");
    } else {
        log("ERROR", "Balance Mode restore had failed operation(s)");
    }
    restored
}

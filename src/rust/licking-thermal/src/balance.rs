use std::fs;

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
    log(
        "INFO",
        &format!("main2: restoring services (agghal='{}')", agghal),
    );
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

    log("INFO", &format!("main1: restoring thermal state (zone='{}')", zone));
    if zone == "0" {
        log("INFO", "zone=0: AliceaFox + HitomiTanaka2");
        universal::alicea_fox();
        universal::hitomi_tanaka2();
    } else {
        log("INFO", "zone=1: HitomiTanaka1");
        universal::hitomi_tanaka1();
    }

    ops::mali(mode, caps, false);
    log("INFO", "sleep 1");
    sleep(1);
    ops::joyose_restore();
    ops::workqueue(mode, false);
    ops::power_supply(mode, caps, false);
    ops::gpufreq_power_limited(mode, caps, false);
    ops::cpufreq(mode, caps, ["1", "0", "0", "1"]);
    log("INFO", "sleep 1");
    sleep(1);
    ops::kgsl(mode, caps, false);
    ops::mtk_thermal_zones(mode, caps, "117", ops::TZ_COOLER_CPU_HEAVY);
    ops::msm_thermal(mode, caps, false);
    ops::ppm(mode, caps, false);
    ops::siskaeee(mode, caps, false);
    log("SUCCESS", "main1: restore steps completed");
}

pub fn run(caps: &Caps) -> bool {
    set_tag("balance");
    log("INFO", "Executing Balance Mode");
    log("INFO", &format!("Chip: {}", caps.describe()));
    let failures_before = operation_failure_count();

    let mut zone = conf("ZONE").unwrap_or_default();
    log("INFO", &format!("thermal.conf ZONE='{}'", zone));
    let stored = read_trim(format!("{}/CurrentZoneState", MODPATH));
    if !stored.is_empty() {
        log("INFO", &format!("CurrentZoneState='{}' overrides ZONE", stored));
        zone = stored;
    }
    let agghal = read_trim(format!("{}/CurrentAggHalState", MODPATH));
    log("INFO", &format!("CurrentAggHalState='{}'", agghal));

    let services_restored = main2(caps, &agghal);
    log("INFO", "sleep 1");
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

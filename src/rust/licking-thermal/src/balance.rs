use std::fs;

use crate::chip::Caps;
use crate::ops::{self, Mode};
use crate::universal;
use crate::util::*;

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

fn main2(caps: &Caps, agghal: &str) {
    let _ = caps;
    if agghal == "1" {
        universal::hal_umount();
    }
    universal::mqsas("start");
    universal::init_thermal("start");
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
    ops::joyose_restore();
    ops::workqueue(mode, false);
    ops::power_supply(mode, caps, false);
    ops::gpufreq_power_limited(mode, caps, false);
    ops::cpufreq(mode, caps, ["1", "0", "0", "1"]);
    sleep(2);
    ops::kgsl(mode, caps, false);
    ops::mtk_thermal_zones(mode, caps, "117", ops::TZ_COOLER_CPU_HEAVY);
    ops::msm_thermal(mode, caps, false);
    ops::ppm(mode, caps, false);
    ops::siskaeee(mode, caps, false);
}

pub fn run(caps: &Caps) {
    log("balance", "INFO", "Executing Balance Mode");

    let hal = conf("HAL").unwrap_or_else(|| "0".to_string());
    let mut zone = conf("ZONE").unwrap_or_default();
    let stored = read_trim(format!("{}/CurrentZoneState", MODPATH));
    if !stored.is_empty() {
        zone = stored;
    }
    let agghal = read_trim(format!("{}/CurrentAggHalState", MODPATH));

    if hal == "1" {
        main2(caps, &agghal);
        sleep(2);
    }

    main1(caps, &zone);

    log("balance", "SUCCESS", "Balance Mode execution completed");
}

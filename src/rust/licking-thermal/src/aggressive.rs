use crate::chip::Caps;
use crate::ops::{self, Mode};
use crate::universal;
use crate::util::*;

pub fn run(caps: &Caps, policy: &str, zone: &str) {
    set_tag("aggressive");
    let mode = Mode::Aggressive;
    let zone = if zone.is_empty() { "0" } else { zone };

    log("INFO", "Executing Agresif Mode");
    log("INFO", &format!("Chip: {}", caps.describe()));
    log(
        "INFO",
        &format!(
            "Arguments: policy='{}', zone='{}'",
            policy, zone
        ),
    );
    write_file(
        format!("{}/CurrentZoneState", MODPATH),
        format!("{}\n", zone),
    );

    universal::zone_policy(policy);

    let agghal = read_trim(format!("{}/CurrentAggHalState", MODPATH));
    log(
        "INFO",
        &format!("CurrentAggHalState='{}' (HAL bind-mount if '1')", agghal),
    );

    ops::siskaeee(mode, caps, true);
    ops::workqueue(mode, true);
    ops::joyose_remove();
    ops::cpufreq(mode, caps, ["0", "1", "2", "3"]);
    ops::gpufreq_power_limited(mode, caps, true);
    log("INFO", "sleep 1");
    sleep(1);
    ops::kgsl(mode, caps, true);
    ops::ppm(mode, caps, true);
    ops::power_supply(mode, caps, true);
    ops::mtk_thermal_zones(mode, caps, "125", ops::TZ_COOLER_NONE);
    ops::msm_thermal(mode, caps, true);
    log("INFO", "sleep 2");
    sleep(2);
    ops::mali(mode, caps, true);
    universal::mqsas("stop");
    if agghal == "1" {
        universal::hal_bind();
        universal::init_thermal("stop");
    }
    log("INFO", "sleep 2");
    sleep(2);

    if zone == "0" {
        log("INFO", "zone=0: LolaTaylor + SweetyFox2 (spoof temp to 30C)");
        universal::lola_taylor();
        log("INFO", "sleep 1");
        sleep(1);
        universal::sweety_fox2();
    } else {
        log("INFO", "zone=1: SweetyFox1 (kill virtual thermal)");
        universal::sweety_fox1();
    }

    universal::cpu_online();

    log("SUCCESS", "Agresif Mode execution completed");
}

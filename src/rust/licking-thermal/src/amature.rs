use crate::chip::Caps;
use crate::ops::{self, Mode};
use crate::universal;
use crate::util::*;

pub fn run(caps: &Caps, policy: &str, zone: &str) {
    set_tag("amature");
    let mode = Mode::Amature;
    let zone = if zone.is_empty() { "0" } else { zone };

    log("INFO", "Executing Amature Mode");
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

    ops::siskaeee(mode, caps, true);
    ops::workqueue(mode, true);
    ops::joyose_remove();
    ops::cpufreq(mode, caps, ["0", "1", "1", "0"]);
    log("INFO", "sleep 1");
    sleep(1);
    ops::gpufreq_power_limited(mode, caps, true);
    ops::kgsl(mode, caps, true);
    ops::ppm(mode, caps, true);
    ops::power_supply(mode, caps, true);
    log("INFO", "sleep 2");
    sleep(2);
    ops::mtk_thermal_zones(mode, caps, "120", ops::TZ_COOLER_NONE);
    ops::msm_thermal(mode, caps, true);
    ops::mali(mode, caps, true);
    universal::mqsas("stop");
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

    log("SUCCESS", "Amature Mode execution completed");
}

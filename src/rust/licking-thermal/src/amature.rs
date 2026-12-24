use crate::chip::Caps;
use crate::ops::{self, Mode};
use crate::universal;
use crate::util::*;

pub fn run(caps: &Caps, policy: &str, zone: &str) {
    set_tag("amature");
    let mode = Mode::Amature;
    let zone = if zone.is_empty() { "0" } else { zone };

    ops::log_operation!(
        "amature",
        &format!(
            "applying (chip={}, policy='{}', zone='{}')",
            caps.describe(),
            policy,
            zone
        ),
        {
            write_file(
                format!("{}/CurrentZoneState", MODPATH),
                format!("{}\n", zone),
            );

            universal::zone_policy(policy);

            ops::siskaeee(mode, caps, true);
            ops::workqueue(mode, true);
            ops::joyose_remove();
            ops::cpufreq(mode, caps, ["0", "1", "1", "0"]);
            sleep(1);
            ops::gpufreq_power_limited(mode, caps, true);
            ops::kgsl(mode, caps, true);
            ops::ppm(mode, caps, true);
            ops::power_supply(mode, caps, true);
            sleep(1);
            ops::mtk_thermal_zones(mode, caps, "120", ops::TZ_COOLER_NONE);
            ops::msm_thermal(mode, caps, true);
            ops::mali(mode, caps, true);
            universal::mqsas("stop");
            sleep(1);

            if zone == "0" {
                universal::lola_taylor();
                universal::sweety_fox2();
            } else {
                universal::sweety_fox1();
            }

            universal::cpu_online();
        }
    );
}

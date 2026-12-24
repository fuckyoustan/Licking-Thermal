use crate::chip::Caps;
use crate::ops::{self, Mode};
use crate::universal;
use crate::util::*;

pub fn run(caps: &Caps, policy: &str, zone: &str) {
    set_tag("aggressive");
    let mode = Mode::Aggressive;
    let zone = if zone.is_empty() { "0" } else { zone };

    ops::log_operation!(
        "aggressive",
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
            sleep(1);
            ops::kgsl(mode, caps, true);
            ops::ppm(mode, caps, true);
            ops::power_supply(mode, caps, true);
            ops::mtk_thermal_zones(mode, caps, "125", ops::TZ_COOLER_NONE);
            ops::msm_thermal(mode, caps, true);
            sleep(1);
            ops::mali(mode, caps, true);
            universal::mqsas("stop");
            if agghal == "1" {
                universal::hal_bind();
                universal::init_thermal("stop");
            }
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

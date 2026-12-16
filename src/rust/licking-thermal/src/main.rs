mod aggressive;
mod amature;
mod balance;
mod chip;
mod daemon;
mod ops;
mod universal;
mod util;

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    let command = args.get(1).map(String::as_str).unwrap_or("daemon");

    match command {
        "daemon" => daemon::run_daemon(),
        "aggressive" => {
            let caps = chip::detect();
            let policy = args.get(2).map(String::as_str).unwrap_or("");
            let zone = args.get(3).map(String::as_str).unwrap_or("");
            aggressive::run(&caps, policy, zone);
        }
        "amature" => {
            let caps = chip::detect();
            let policy = args.get(2).map(String::as_str).unwrap_or("");
            let zone = args.get(3).map(String::as_str).unwrap_or("");
            amature::run(&caps, policy, zone);
        }
        "balance" => {
            let caps = chip::detect();
            balance::run(&caps);
        }
        "detect" => {
            let caps = chip::detect();
            println!(
                "soc={:?} mali={} miui={}",
                caps.soc, caps.mali, caps.miui
            );
        }
        other => {
            eprintln!("licking-thermal: unknown mode '{}'", other);
            std::process::exit(2);
        }
    }
}

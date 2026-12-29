mod aggressive;
mod amature;
mod balance;
mod charge;
mod chip;
mod daemon;
mod ops;
mod recovery;
mod universal;
mod util;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let command = args.get(1).map(|s| s.as_str()).unwrap_or("daemon");

    match command {
        "daemon" => {
            daemon::run_daemon();
        }
        "aggressive" | "amature" => {
            let caps = chip::detect();
            let policy = args.get(2).cloned().unwrap_or_default();
            let zone = args.get(3).cloned().unwrap_or_default();
            if command == "aggressive" {
                aggressive::run(&caps, &policy, &zone);
            } else {
                amature::run(&caps, &policy, &zone);
            }
        }
        "balance" => {
            let caps = chip::detect();
            balance::run(&caps);
        }
        "detect" => {
            util::set_tag("detect");
            let caps = chip::detect();
            println!("{}", caps.describe());
        }
        _ => {
            eprintln!("LickT: unknown mode '{}'", command);
            std::process::exit(2);
        }
    }
}

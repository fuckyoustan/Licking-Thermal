mod balance;
mod charge;
mod chip;
mod daemon;
mod mtk;
mod ops;
mod persistent;
mod recovery;
mod universal;
mod util;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let command = args.get(1).map(|s| s.as_str()).unwrap_or("daemon");

    match command {
        "daemon" | "aggressive" | "amature" | "balance" | "uninstall" => {
            std::process::exit(daemon::run_command(command, &args));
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

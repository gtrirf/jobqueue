use crate::config::{EVENTS_PATH, HOST, JOB_TIMEOUT, JOURNAL_PATH, MAX_ATTEMPTS, PORT};

const LOGO: &str = r"
██        ██████  ██      ██  ████████  ██      ██  ████████
██          ██    ████    ██  ██        ██      ██  ██    ██
██          ██    ██  ██  ██  ██████    ██      ██  ████████
██          ██    ██    ████  ██        ██      ██  ██
████████  ██████  ██      ██  ████████    ██████    ██
";

pub fn print_banner(restored: usize, next_id: u64) {
    println!("{LOGO}");
    println!("   v{}  |  simple job queue, std only, at-least-once", env!("CARGO_PKG_VERSION"));
    println!();
    println!("   address   : {HOST}:{PORT}");
    println!("   pid       : {}", std::process::id());
    println!("   journal   : {JOURNAL_PATH}");
    println!("   events    : {EVENTS_PATH}");
    println!("   timeout   : {}s, max attempts: {MAX_ATTEMPTS}", JOB_TIMEOUT.as_secs());
    println!("   restored  : {restored} jobs (next id: {next_id})");
    println!("   commands  : ADD <text>, TAKE, CONFIRM <id>, FAIL <id>");
    println!("");
}
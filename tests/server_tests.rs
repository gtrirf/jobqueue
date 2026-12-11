use job_queue::server::serve;
use job_queue::storage::line_reader;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

// Har test o'z log fayliga ega bo'lishi kerak (testlar parallel ishlaydi).
// Fayl nomi test nomidan olinadi; eski fayl bo'lsa, avval o'chiriladi.
fn temp_log(name: &str) -> String {
    let path = std::env::temp_dir().join(format!("jq_server_{}_{}.log", std::process::id(), name));
    let _ = fs::remove_file(&path);
    path.to_str().unwrap().to_string()
}

// Serverni bo'sh portda (0 = tizim o'zi tanlaydi) alohida threadda ishga tushiradi.
// Thread kerak, chunki serve() cheksiz aylanadi; test esa shu orada mijoz bo'lib ishlaydi.
fn start_server(log_path: &str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let log_path = log_path.to_string();
    thread::spawn(move || serve(listener, &log_path));
    addr
}

// Bitta buyruq yuboradi (bitta ulanish), bitta qator javob oladi
fn send(addr: &str, command: &str) -> String {
    let mut stream = TcpStream::connect(addr).unwrap();
    stream.write_all(command.as_bytes()).unwrap();
    let mut reply = String::new();
    BufReader::new(&stream).read_line(&mut reply).unwrap();
    reply
}

#[test]
fn add_returns_increasing_ids() {
    let addr = start_server(&temp_log("ids"));
    assert_eq!(send(&addr, "ADD a\n"), "1\n");
    assert_eq!(send(&addr, "ADD b\n"), "2\n");
}

#[test]
fn take_returns_added_job() {
    let addr = start_server(&temp_log("take"));
    send(&addr, "ADD hello\n");
    assert_eq!(send(&addr, "TAKE\n"), "1 hello\n");
}

#[test]
fn take_from_empty_server_returns_empty() {
    let addr = start_server(&temp_log("empty"));
    assert_eq!(send(&addr, "TAKE\n"), "EMPTY\n");
}

#[test]
fn payload_with_spaces_survives_round_trip() {
    let addr = start_server(&temp_log("spaces"));
    send(&addr, "ADD hello big world\n");
    assert_eq!(send(&addr, "TAKE\n"), "1 hello big world\n");
}

#[test]
fn full_cycle_add_take_confirm() {
    let addr = start_server(&temp_log("cycle"));
    send(&addr, "ADD work\n");
    send(&addr, "TAKE\n");
    assert_eq!(send(&addr, "CONFIRM 1\n"), "OK\n");
    // tasdiqlangan job qayta chiqmaydi
    assert_eq!(send(&addr, "TAKE\n"), "EMPTY\n");
}

#[test]
fn second_confirm_of_same_job_is_error() {
    let addr = start_server(&temp_log("double_confirm"));
    send(&addr, "ADD work\n");
    send(&addr, "TAKE\n");
    send(&addr, "CONFIRM 1\n");
    assert!(send(&addr, "CONFIRM 1\n").starts_with("ERR"));
}

#[test]
fn confirm_before_take_is_error() {
    let addr = start_server(&temp_log("confirm_early"));
    send(&addr, "ADD work\n");
    assert!(send(&addr, "CONFIRM 1\n").starts_with("ERR"));
}

#[test]
fn jobs_are_taken_in_order() {
    let addr = start_server(&temp_log("order"));
    send(&addr, "ADD first\n");
    send(&addr, "ADD second\n");
    assert_eq!(send(&addr, "TAKE\n"), "1 first\n");
    assert_eq!(send(&addr, "TAKE\n"), "2 second\n");
}

#[test]
fn unknown_command_returns_error_and_server_keeps_working() {
    let addr = start_server(&temp_log("unknown"));
    assert!(send(&addr, "HELLO\n").starts_with("ERR"));
    assert!(send(&addr, "CONFIRM abc\n").starts_with("ERR"));
    // xatodan keyin server ishlashda davom etadi
    assert_eq!(send(&addr, "ADD ok\n"), "1\n");
}

#[test]
fn crlf_line_ending_is_accepted() {
    let addr = start_server(&temp_log("crlf"));
    assert_eq!(send(&addr, "ADD hi\r\n"), "1\n");
}

// ADD, TAKE, CONFIRM voqealari id bilan logga yoziladi
#[test]
fn successful_commands_are_written_to_log() {
    let log = temp_log("log_written");
    let addr = start_server(&log);
    send(&addr, "ADD hello world\n");
    send(&addr, "TAKE\n");
    send(&addr, "CONFIRM 1\n");
    assert_eq!(line_reader(&log), vec!["ADD 1 hello world", "TAKE 1", "CONFIRM 1"]);
    fs::remove_file(&log).unwrap();
}

// Holatni o'zgartirmagan buyruqlar logga tushmaydi
#[test]
fn failed_and_empty_commands_are_not_logged() {
    let log = temp_log("log_not_written");
    let addr = start_server(&log);
    send(&addr, "TAKE\n");        // EMPTY
    send(&addr, "CONFIRM 7\n");   // ERR: job yo'q
    send(&addr, "HELLO\n");       // ERR: noma'lum buyruq
    send(&addr, "CONFIRM abc\n"); // ERR: noto'g'ri id
    assert_eq!(line_reader(&log), Vec::<String>::new());
    fs::remove_file(&log).unwrap();
}
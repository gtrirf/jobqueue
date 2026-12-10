use job_queue::server::serve;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

// Serverni bo'sh portda (0 = tizim o'zi tanlaydi) alohida threadda ishga tushiradi
fn start_server() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    thread::spawn(move || serve(listener));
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
    let addr = start_server();
    assert_eq!(send(&addr, "ADD a\n"), "1\n");
    assert_eq!(send(&addr, "ADD b\n"), "2\n");
}

#[test]
fn take_returns_added_job() {
    let addr = start_server();
    send(&addr, "ADD hello\n");
    assert_eq!(send(&addr, "TAKE\n"), "1 hello\n");
}

#[test]
fn take_from_empty_server_returns_empty() {
    let addr = start_server();
    assert_eq!(send(&addr, "TAKE\n"), "EMPTY\n");
}

#[test]
fn payload_with_spaces_survives_round_trip() {
    let addr = start_server();
    send(&addr, "ADD hello big world\n");
    assert_eq!(send(&addr, "TAKE\n"), "1 hello big world\n");
}

#[test]
fn full_cycle_add_take_confirm() {
    let addr = start_server();
    send(&addr, "ADD work\n");
    send(&addr, "TAKE\n");
    assert_eq!(send(&addr, "CONFIRM 1\n"), "OK\n");
    // tasdiqlangan job qayta chiqmaydi
    assert_eq!(send(&addr, "TAKE\n"), "EMPTY\n");
}

#[test]
fn second_confirm_of_same_job_is_error() {
    let addr = start_server();
    send(&addr, "ADD work\n");
    send(&addr, "TAKE\n");
    send(&addr, "CONFIRM 1\n");
    assert!(send(&addr, "CONFIRM 1\n").starts_with("ERR"));
}

#[test]
fn confirm_before_take_is_error() {
    let addr = start_server();
    send(&addr, "ADD work\n");
    assert!(send(&addr, "CONFIRM 1\n").starts_with("ERR"));
}

#[test]
fn jobs_are_taken_in_order() {
    let addr = start_server();
    send(&addr, "ADD first\n");
    send(&addr, "ADD second\n");
    assert_eq!(send(&addr, "TAKE\n"), "1 first\n");
    assert_eq!(send(&addr, "TAKE\n"), "2 second\n");
}

#[test]
fn unknown_command_returns_error_and_server_keeps_working() {
    let addr = start_server();
    assert!(send(&addr, "HELLO\n").starts_with("ERR"));
    assert!(send(&addr, "CONFIRM abc\n").starts_with("ERR"));
    // xatodan keyin server ishlashda davom etadi
    assert_eq!(send(&addr, "ADD ok\n"), "1\n");
}

#[test]
fn crlf_line_ending_is_accepted() {
    let addr = start_server();
    assert_eq!(send(&addr, "ADD hi\r\n"), "1\n");
}
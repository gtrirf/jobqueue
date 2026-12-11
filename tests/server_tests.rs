use job_queue::server::serve;
use job_queue::storage::line_reader;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

// Har test o'z journal va events fayllariga ega bo'lishi kerak (testlar parallel ishlaydi).
fn temp_log(name: &str) -> String {
    let path = std::env::temp_dir().join(format!("jq_server_{}_{}.journal", std::process::id(), name));
    let path = path.to_str().unwrap().to_string();
    let _ = fs::remove_file(&path);
    let _ = fs::remove_file(events_of(&path));
    path
}

// Journalga mos events fayl nomi
fn events_of(log_path: &str) -> String {
    format!("{log_path}.events")
}

// Serverni bo'sh portda (0 = tizim o'zi tanlaydi) alohida threadda ishga tushiradi.
fn start_server(log_path: &str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let log_path = log_path.to_string();
    let events_path = events_of(&log_path);
    thread::spawn(move || serve(listener, &log_path, &events_path));
    addr
}

// Bitta buyruq yuboradi, bitta qator javob oladi. Funksiya tugaganda ulanish yopiladi
// va server keyingi mijozga o'tadi.
fn send(addr: &str, command: &str) -> String {
    let mut stream = TcpStream::connect(addr).unwrap();
    stream.write_all(command.as_bytes()).unwrap();
    let mut reply = String::new();
    BufReader::new(&stream).read_line(&mut reply).unwrap();
    reply
}

// ---------- asosiy buyruqlar ----------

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
    assert_eq!(send(&addr, "ADD ok\n"), "1\n");
}

#[test]
fn crlf_line_ending_is_accepted() {
    let addr = start_server(&temp_log("crlf"));
    assert_eq!(send(&addr, "ADD hi\r\n"), "1\n");
}

// ---------- bitta ulanishda ko'p buyruq ----------

#[test]
fn one_connection_can_send_many_commands() {
    let addr = start_server(&temp_log("persistent"));
    let stream = TcpStream::connect(&addr).unwrap();
    let mut reader = BufReader::new(&stream);
    let mut writer = &stream;

    let mut ask = |command: &str| -> String {
        writer.write_all(command.as_bytes()).unwrap();
        let mut reply = String::new();
        reader.read_line(&mut reply).unwrap();
        reply
    };

    assert_eq!(ask("ADD work\n"), "1\n");
    assert_eq!(ask("TAKE\n"), "1 work\n");
    assert_eq!(ask("CONFIRM 1\n"), "OK\n");
    assert_eq!(ask("TAKE\n"), "EMPTY\n");
}

#[test]
fn client_that_connects_and_leaves_does_not_stop_the_server() {
    let addr = start_server(&temp_log("silent_client"));
    drop(TcpStream::connect(&addr).unwrap()); // hech narsa yubormasdan yopildi
    assert_eq!(send(&addr, "ADD ok\n"), "1\n");
}

// ---------- journal (restore.journal) ----------

#[test]
fn successful_commands_are_written_to_journal() {
    let log = temp_log("log_written");
    let addr = start_server(&log);
    send(&addr, "ADD hello world\n");
    send(&addr, "TAKE\n");
    send(&addr, "CONFIRM 1\n");
    assert_eq!(line_reader(&log), vec!["ADD 1 hello world", "TAKE 1", "CONFIRM 1"]);
}

#[test]
fn failed_and_empty_commands_are_not_written_to_journal() {
    let log = temp_log("log_not_written");
    let addr = start_server(&log);
    send(&addr, "TAKE\n");        // EMPTY
    send(&addr, "CONFIRM 7\n");   // ERR: job yo'q
    send(&addr, "HELLO\n");       // ERR: noma'lum buyruq
    send(&addr, "CONFIRM abc\n"); // ERR: noto'g'ri id
    assert_eq!(line_reader(&log), Vec::<String>::new());
}

// ---------- events.log ----------

#[test]
fn events_file_records_commands_with_timestamp() {
    let log = temp_log("events");
    let addr = start_server(&log);
    send(&addr, "ADD hello\n");
    send(&addr, "TAKE\n");
    send(&addr, "CONFIRM 1\n");

    let events = line_reader(&events_of(&log));
    assert_eq!(events.len(), 3);
    assert!(events[0].starts_with("timestamp=20"));       // "timestamp=2026-..."
    assert!(events[0].contains("[ADD] [id = 1] [payload = hello]"));
    assert!(events[1].contains("[TAKE] [id = 1]"));
    assert!(events[2].contains("[CONFIRM] [id = 1]"));
}

#[test]
fn events_file_also_records_errors() {
    let log = temp_log("events_err");
    let addr = start_server(&log);
    send(&addr, "HELLO\n");
    send(&addr, "CONFIRM 5\n");

    let events = line_reader(&events_of(&log));
    assert_eq!(events.len(), 2);
    assert!(events.iter().all(|e| e.contains("[ERR]")));
}

#[test]
fn events_do_not_affect_journal() {
    // journalga faqat holat o'zgarishlari tushadi; xatolar faqat events da
    let log = temp_log("separate_files");
    let addr = start_server(&log);
    send(&addr, "HELLO\n");
    assert!(line_reader(&log).is_empty());
    assert_eq!(line_reader(&events_of(&log)).len(), 1);
}

// ---------- restart ----------

#[test]
fn state_is_restored_after_restart() {
    let log = temp_log("restart");

    {
        let addr = start_server(&log);
        send(&addr, "ADD first\n");
        send(&addr, "ADD second\n");
        send(&addr, "ADD third\n");
        send(&addr, "TAKE\n");          // 1 first
        send(&addr, "CONFIRM 1\n");     // 1 bajarildi
    }

    let addr2 = start_server(&log);
    assert_eq!(send(&addr2, "TAKE\n"), "2 second\n");
    assert_eq!(send(&addr2, "TAKE\n"), "3 third\n");
    assert_eq!(send(&addr2, "ADD fourth\n"), "4\n"); // eski idlar qayta ishlatilmaydi
}

#[test]
fn taken_job_can_be_confirmed_after_restart() {
    let log = temp_log("restart_confirm");

    {
        let addr = start_server(&log);
        send(&addr, "ADD work\n");
        send(&addr, "TAKE\n"); // worker oldi, tasdiqlashga ulgurmadi
    }

    let addr2 = start_server(&log);
    // worker qaytib keldi va o'z jobini tasdiqlaydi
    assert_eq!(send(&addr2, "CONFIRM 1\n"), "OK\n");
    assert_eq!(send(&addr2, "TAKE\n"), "EMPTY\n");
}

#[test]
fn taken_job_is_not_given_again_right_after_restart() {
    let log = temp_log("restart_not_pending");

    {
        let addr = start_server(&log);
        send(&addr, "ADD work\n");
        send(&addr, "TAKE\n");
    }

    let addr2 = start_server(&log);
    // job hali in_progress (timeout kutilmoqda), shuning uchun darrov berilmaydi
    assert_eq!(send(&addr2, "TAKE\n"), "EMPTY\n");
}

#[test]
fn dead_job_in_journal_is_not_restored() {
    let log = temp_log("restart_dead");
    // journalni qo'lda tayyorlaymiz: job 3 marta olingan va o'lgan deb yozilgan
    fs::write(&log, "ADD 1 bad\nTAKE 1\nTAKE 1\nTAKE 1\nDEAD 1\nADD 2 good\n").unwrap();

    let addr = start_server(&log);
    assert_eq!(send(&addr, "TAKE\n"), "2 good\n");
    assert_eq!(send(&addr, "TAKE\n"), "EMPTY\n");
    assert_eq!(send(&addr, "ADD new\n"), "3\n"); // 1 va 2 ishlatilgan
}

// ---------- FAIL ----------

#[test]
fn fail_returns_job_to_queue() {
    let addr = start_server(&temp_log("fail_back"));
    send(&addr, "ADD work\n");
    send(&addr, "TAKE\n");
    assert_eq!(send(&addr, "FAIL 1\n"), "OK\n");
    // job darrov qayta olinadi
    assert_eq!(send(&addr, "TAKE\n"), "1 work\n");
}

#[test]
fn fail_of_unknown_job_is_error() {
    let addr = start_server(&temp_log("fail_unknown"));
    assert!(send(&addr, "FAIL 9\n").starts_with("ERR"));
}

#[test]
fn fail_without_id_is_error() {
    let addr = start_server(&temp_log("fail_noid"));
    assert!(send(&addr, "FAIL\n").starts_with("ERR"));
    assert_eq!(send(&addr, "ADD ok\n"), "1\n"); // server ishlashda davom etadi
}

// FAIL journalga yozilmaydi (urinish TAKE da hisoblangan, replay uchun kerak emas).
#[test]
fn fail_is_not_written_to_journal() {
    let log = temp_log("fail_journal");
    let addr = start_server(&log);
    send(&addr, "ADD work\n");
    send(&addr, "TAKE\n");
    send(&addr, "FAIL 1\n");
    assert_eq!(line_reader(&log), vec!["ADD 1 work", "TAKE 1"]);
}

// FAIL events logga yoziladi.
#[test]
fn fail_is_written_to_events() {
    let log = temp_log("fail_events");
    let addr = start_server(&log);
    send(&addr, "ADD work\n");
    send(&addr, "TAKE\n");
    send(&addr, "FAIL 1\n");
    let events = line_reader(&events_of(&log));
    assert!(events.iter().any(|e| e.contains("[FAIL] [id = 1]")));
}

// 3 marta FAIL: job o'ladi, journalga DEAD yoziladi, events da [DEAD] bor.
// (Timeout kutmasdan, TCP orqali dead yo'lini tekshiradi.)
#[test]
fn three_fails_kill_job_and_write_dead_to_journal() {
    let log = temp_log("fail_dead");
    let addr = start_server(&log);
    send(&addr, "ADD bad\n");
    for _ in 0..3 {
        assert_eq!(send(&addr, "TAKE\n"), "1 bad\n");
        assert_eq!(send(&addr, "FAIL 1\n"), "OK\n");
    }
    assert_eq!(send(&addr, "TAKE\n"), "EMPTY\n");
    assert_eq!(
        line_reader(&log),
        vec!["ADD 1 bad", "TAKE 1", "TAKE 1", "TAKE 1", "DEAD 1"]
    );
    let events = line_reader(&events_of(&log));
    assert!(events.iter().any(|e| e.contains("[DEAD] [id = 1] [attempts = 3] [payload = bad]")));
}

// O'lgan job restartdan keyin tirilmaydi (asosiy xato tuzatildi).
#[test]
fn job_killed_by_fail_stays_dead_after_restart() {
    let log = temp_log("fail_dead_restart");
    {
        let addr = start_server(&log);
        send(&addr, "ADD bad\n");
        for _ in 0..3 {
            send(&addr, "TAKE\n");
            send(&addr, "FAIL 1\n");
        }
    }
    let addr2 = start_server(&log);
    assert_eq!(send(&addr2, "TAKE\n"), "EMPTY\n");
    assert_eq!(send(&addr2, "ADD new\n"), "2\n"); // 1 qayta ishlatilmaydi
}
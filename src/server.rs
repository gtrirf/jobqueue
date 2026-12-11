use crate::protocol::{command_parser, Command};
use crate::queue::JobQueue;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use crate::storage::{line_reader, replay, Storage};
use crate::config::{HOST, JOURNAL_PATH, PORT, EVENTS_PATH};
use crate::timefmt::format_timestamp;
use std::time::{SystemTime, UNIX_EPOCH};
use crate::banner::print_banner;

pub fn run() {  
    let listener = TcpListener::bind(format!("{HOST}:{PORT}")).unwrap();
    println!("listening: {HOST}:{PORT}");
    serve(listener, JOURNAL_PATH, EVENTS_PATH);
}

pub fn log_event(events: &mut Storage, msg: &str){
    let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    let line = format!("timestamp={} {msg}", format_timestamp(ts));
    println!("[event] {msg}");
    events.append(&line);
}

pub fn log_dead(queue: &mut JobQueue, storage:&mut Storage, events:&mut Storage) {
    for job in queue.drain_dead() {
        storage.append(&format!("DEAD {}", job.id));
        log_event(events, &format!("[DEAD] [id = {}] [attempts = {}] [payload = {}]",
            job.id, job.attempts, job.payload));
    }
}

pub fn serve(listener: TcpListener, log_path: &str, events_path: &str) {
    let lines = line_reader(log_path);
    let (jobs, next_id) = replay(&lines);
    let restored = jobs.len();
    let mut queue = JobQueue::from_jobs(jobs, next_id);
    let mut storage = Storage::open(log_path);
    let mut events = Storage::open(events_path);

    print_banner(restored, next_id);

    for stream in listener.incoming() {
        let stream = stream.unwrap();
        let mut reader = BufReader::new(&stream);
        let mut writer = &stream;

        loop {
            let mut line = String::new();
            let n = match reader.read_line(&mut line) {
                Ok(n)=>n, 
                Err(_)=>break,
            };
            if n == 0 {
                break;
            }

            let response: String = handle_line(&line, &mut queue, &mut storage, &mut events);
            if writer.write_all(response.as_bytes()).is_err() {
                break;
            }
        }
    }
}

fn handle_line(line: &str, queue: &mut JobQueue, storage:&mut Storage, events: &mut Storage) -> String {
    match command_parser(&line){
            Ok(Command::Add(payload))=>{
                let id = queue.add(payload.clone());
                storage.append(&format!("ADD {id} {payload}"));
                log_event(events, &format!("[ADD] [id = {id}] [payload = {payload}]"));
                format!("{id}\n")
            },

            Ok(Command::Take)=>{
                let job = queue.take();
                log_dead(queue, storage, events);
                match job {
                    Some(job)=>{
                        storage.append(&format!("TAKE {}", job.id));
                        log_event(events, &format!("[TAKE] [id = {}]", job.id));
                        format!("{} {}\n",job.id, job.payload)
                    }
                    None=>"EMPTY\n".to_string(),
                }
            },

            Ok(Command::Fail(id))=> match queue.fail(id) {
                Ok(_)=>{
                    log_dead(queue, storage, events);
                    log_event(events, &format!("[FAIL] [id = {id}]"));
                    "OK\n".to_string()
                }
                Err(e)=>{
                    log_event(events, &format!("[ERR] [FAIL] = [{e}]"));
                    format!("ERR {e}\n")
                }
            },

            Ok(Command::Confirm(id))=>match queue.confirm(id) {
                Ok(_)=>{
                    storage.append(&format!("CONFIRM {id}"));
                    log_event(events, &format!("[CONFIRM] [id = {}]", id));
                    "OK\n".to_string()
                }
                Err(e)=>{
                    log_event(events, &format!("[ERR] [CONFIRM] = [{e}]"));
                    format!("ERR {e}\n")
                }
            },
            
            Err(message)=>{
                log_event(events, &format!("[ERR] [{message}]"));
                format!("ERR {message}\n")
            }
        }
}
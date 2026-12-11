use crate::protocol::{command_parser, Command};
use crate::queue::JobQueue;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use crate::storage::{line_reader, replay, Storage};
use crate::config::{HOST, JOURNAL_PATH, PORT};

pub fn run() {  
    let listener = TcpListener::bind(format!("{HOST}:{PORT}")).unwrap();
    println!("listening: {HOST}:{PORT}");
    serve(listener, JOURNAL_PATH);
}

pub fn serve(listener: TcpListener, log_path: &str) {
    let lines = line_reader(log_path);
    let (jobs, next_id) = replay(&lines);
    let mut queue = JobQueue::from_jobs(jobs, next_id);
    let mut storage = Storage::open(log_path);

    for stream in listener.incoming() {
        let mut stream = stream.unwrap();

        let mut reader = BufReader::new(&stream);
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();

        let response: String = match command_parser(&line){
            Ok(Command::Add(payload))=>{
                let id = queue.add(payload.clone());
                storage.append(&format!("ADD {id} {payload}"));
                format!("{id}\n")
            },
            Ok(Command::Take)=>{
                match queue.take() {
                    Some(job)=>{
                        storage.append(&format!("TAKE {}", job.id));
                        format!("{} {}\n",job.id, job.payload)
                    }
                    None=>"EMPTY\n".to_string(),
                }
            },
            Ok(Command::Confirm(id))=>match queue.confirm(id) {
                Ok(_)=>{
                    storage.append(&format!("CONFIRM {id}"));
                    "OK\n".to_string()
                }
                Err(e)=>format!("ERR {e}\n")
            },
            Err(message)=>format!("ERR {message}\n"),
        };
        stream.write_all(response.as_bytes()).unwrap();
    }
}
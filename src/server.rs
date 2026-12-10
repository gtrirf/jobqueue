use crate::protocol::{command_parser, Command};
use crate::queue::JobQueue;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;

pub fn run() {  
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    println!("listening: 7878");
    serve(listener);

}

pub fn serve(listener: TcpListener) {
    let mut queue = JobQueue::new();
    for stream in listener.incoming() {
        let mut stream = stream.unwrap();

        let mut reader = BufReader::new(&stream);
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();

        let response: String = match command_parser(&line){
            Ok(Command::Add(payload))=>{
                let id = queue.add(payload);
                format!("{id}\n")
            },
            Ok(Command::Take)=>{
                match queue.take() {
                    Some(job)=>format!("{} {}\n",job.id, job.payload),
                    None=>"EMPTY\n".to_string(),
                }
            },
            Ok(Command::Confirm(id))=>match queue.confirm(id) {
                Ok(_)=>"OK\n".to_string(),
                Err(e)=>format!("ERR {e}\n")
            },
            Err(message)=>format!("ERR {message}\n"),
        };
        stream.write_all(response.as_bytes()).unwrap();
    }
}
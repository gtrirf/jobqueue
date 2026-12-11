use std::fs::{File, OpenOptions};
use std::io::{Write, BufRead, BufReader};
use crate::queue::Job;
use std::collections::HashMap;

pub struct Storage {
    file: File,
}

impl Storage {
    pub fn open(path: &str) -> Storage {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap();
        Storage {file}
    }

    pub fn append(&mut self, line: &str) {
        writeln!(self.file, "{line}").unwrap();
    }
}   

pub fn line_reader(path: &str) -> Vec<String> {
    match File::open(path) {
        Ok(file) =>{
            let reader = BufReader::new(file);
            let mut  result: Vec<String> = Vec::new();
            for line in reader.lines() {
                let text = line.unwrap();
                result.push(text);
            }
            result
        }
        Err(_)=> Vec::new(),
    }
}

pub fn replay(lines: &[String])-> (Vec<Job>, u64)   {
    let mut map: HashMap<u64, Job> = HashMap::new();
    let mut max_id: u64 = 0;

    for line in lines {
        let (cmd, rest) = match line.split_once(' ') {
            Some((a,b))=>(a, b),
            None=>continue,
        };
        match cmd {
            "ADD"=>{
                if let Some((id_text, payload)) = rest.split_once(' ') {
                    if let Ok(id) = id_text.parse::<u64>() {
                        map.insert(id, Job {
                            id, 
                            payload: payload.to_string(),
                            attempts: 0
                         });
                         if id > max_id {
                            max_id = id;
                         }
                    }
                }
            }
            "TAKE"=>{
                if let Ok(id) = rest.parse::<u64>(){
                    if let Some(job) = map.get_mut(&id) {
                        job.attempts+=1;
                    }
                }
            }
            "CONFIRM" | "DEAD"=>{
                if let Ok(id) = rest.parse::<u64>(){
                    map.remove(&id);
                }
            }
            _=>continue,
        }
    }

    let mut jobs: Vec<Job> = map.into_values().collect();
    jobs.sort_by_key(|j|j.id);
    (jobs,max_id+1)
}
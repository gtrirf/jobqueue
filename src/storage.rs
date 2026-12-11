use std::fs::{File, OpenOptions};
use std::io::{Write, BufRead, BufReader};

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

pub fn read_lines(path: &str) -> Vec<String> {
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
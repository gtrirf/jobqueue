#[derive(Debug, PartialEq)]
pub enum Command {
    Add(String),
    Take, 
    Confirm(u64),
    Fail(u64),
}

pub fn command_parser(line: &str)-> Result<Command, String>{
    let line = line.trim_start().trim_end_matches(['\r', '\n']);

    let (cmd, payload) = match line.split_once(' ') {
        Some((a, b))=>(a, b),
        None=>(line,""),
    };

    match cmd.to_uppercase().as_str() {
        "ADD"=>{
            if payload.is_empty() {
                Err("payload is empty!".to_string())
            } else {
                Ok(Command::Add(payload.to_string()))
            }
        },
        "CONFIRM"=>match payload.trim().parse::<u64>() {
            Ok(id)=>Ok(Command::Confirm(id)),
            Err(_)=>Err("Id was never given or missing!".to_string()),
        },
        "FAIL"=>match payload.trim().parse::<u64>() {
            Ok(id)=>Ok(Command::Fail(id)),
            Err(_)=>Err("Id was never given or missing!".to_string()),
        }
        "TAKE"=>Ok(Command::Take),
        _ => Err(format!("{} command not found. Please use only ADD <text>, TAKE, CONFIRM <id>, FAIL <id>", cmd.to_uppercase()))
    }
}
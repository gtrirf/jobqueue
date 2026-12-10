use job_queue::protocol::{command_parser, Command};

#[test]
fn parses_add_with_payload() {
    assert_eq!(command_parser("ADD hello"), Ok(Command::Add("hello".to_string())));
}

#[test]
fn add_keeps_spaces_inside_payload() {
    assert_eq!(command_parser("ADD hello big world"), Ok(Command::Add("hello big world".to_string())));
}

#[test]
fn add_without_payload_is_error() {
    assert!(command_parser("ADD").is_err());
}

#[test]
fn parses_take() {
    assert_eq!(command_parser("TAKE"), Ok(Command::Take));
}

#[test]
fn parses_confirm_with_id() {
    assert_eq!(command_parser("CONFIRM 5"), Ok(Command::Confirm(5)));
}

#[test]
fn confirm_with_non_number_is_error() {
    assert!(command_parser("CONFIRM abc").is_err());
}

#[test]
fn confirm_without_id_is_error() {
    assert!(command_parser("CONFIRM").is_err());
}

#[test]
fn unknown_command_is_error() {
    assert!(command_parser("HELLO").is_err());
}

#[test]
fn empty_line_is_error() {
    assert!(command_parser("").is_err());
}

#[test]
fn command_names_are_case_insensitive() {
    assert_eq!(command_parser("add hi"), Ok(Command::Add("hi".to_string())));
    assert_eq!(command_parser("take"), Ok(Command::Take));
}

#[test]
fn trailing_newline_and_crlf_are_removed() {
    assert_eq!(command_parser("ADD hello\n"), Ok(Command::Add("hello".to_string())));
    assert_eq!(command_parser("ADD hello\r\n"), Ok(Command::Add("hello".to_string())));
}
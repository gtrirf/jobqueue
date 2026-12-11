use job_queue::storage::{line_reader, Storage};
use std::fs;

// Har test o'z vaqtinchalik faylini oladi (testlar parallel ishlaydi, fayllar to'qnashmasligi kerak).
// Fayl avval o'chiriladi, shunda oldingi ishga tushishdan qolgan narsa xalaqit bermaydi.
fn temp_path(name: &str) -> String {
    let path = std::env::temp_dir().join(format!("jq_{}_{}.log", std::process::id(), name));
    let _ = fs::remove_file(&path);
    path.to_str().unwrap().to_string()
}

// Fayl yo'q bo'lsa xato emas, bo'sh ro'yxat (server birinchi marta ishga tushganda)
#[test]
fn reading_missing_file_gives_empty_list() {
    let path = temp_path("missing");
    assert_eq!(line_reader(&path), Vec::<String>::new());
}

// open fayl yo'q bo'lsa yaratadi (yozmasdan ham fayl paydo bo'ladi)
#[test]
fn open_creates_the_file() {
    let path = temp_path("creates");
    let _storage = Storage::open(&path);
    assert!(fs::metadata(&path).is_ok());
    fs::remove_file(&path).unwrap();
}

// yozilgan qatorlar o'qilganda xuddi shu tartibda qaytadi
#[test]
fn appended_lines_are_read_back_in_order() {
    let path = temp_path("order");
    let mut storage = Storage::open(&path);
    storage.append("ADD 1 hello");
    storage.append("TAKE 1");
    storage.append("CONFIRM 1");
    assert_eq!(line_reader(&path), vec!["ADD 1 hello", "TAKE 1", "CONFIRM 1"]);
    fs::remove_file(&path).unwrap();
}

// bo'sh joy va vergul payload ichida buzilmaydi
#[test]
fn spaces_and_commas_are_preserved() {
    let path = temp_path("spaces");
    let mut storage = Storage::open(&path);
    storage.append("ADD 2 hello, big world");
    assert_eq!(line_reader(&path), vec!["ADD 2 hello, big world"]);
    fs::remove_file(&path).unwrap();
}

// server qayta ishga tushsa (open yana chaqirilsa) eski qatorlar o'chmaydi, yangilari oxiriga qo'shiladi
#[test]
fn reopening_appends_instead_of_overwriting() {
    let path = temp_path("reopen");
    {
        let mut first = Storage::open(&path);
        first.append("ADD 1 a");
    } // first shu yerda yopiladi (drop), server o'chgandek
    let mut second = Storage::open(&path);
    second.append("ADD 2 b");
    assert_eq!(line_reader(&path), vec!["ADD 1 a", "ADD 2 b"]);
    fs::remove_file(&path).unwrap();
}

// yozish darrov faylda ko'rinadi (flush qilmasdan ham, chunki File buferlamaydi)
#[test]
fn written_line_is_visible_immediately() {
    let path = temp_path("immediate");
    let mut storage = Storage::open(&path);
    storage.append("ADD 1 x");
    // storage hali ochiq, lekin qator allaqachon o'qiladi
    assert_eq!(line_reader(&path), vec!["ADD 1 x"]);
    fs::remove_file(&path).unwrap();
}
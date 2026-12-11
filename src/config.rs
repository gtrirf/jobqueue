use std::time::Duration;

pub const HOST: &str = "127.0.0.1";
pub const PORT: u16 = 8837;
pub const JOURNAL_PATH: &str = "restore.journal";
pub const JOB_TIMEOUT: Duration = Duration::from_secs(3);
pub const MAX_ATTEMPTS: u8 = 3;
pub const EVENTS_PATH: &str = "events.log";
pub const TZ_OFFSET_SECS: u64 = 5 * 3600; // Toshkent UTC+5
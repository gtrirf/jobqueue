use crate::config::TZ_OFFSET_SECS;

// bu kodni man yozmadim !
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = (if z >= 0 { z } else { z - 146_096 }) / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Unix soniyani "2026-12-11 18:00:00" ko'rinishiga aylantiradi (mahalliy vaqt)
pub fn format_timestamp(unix_secs: u64) -> String {
    let local = unix_secs + TZ_OFFSET_SECS;
    let days = (local / 86_400) as i64;
    let rem = local % 86_400;
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}", rem / 3600, rem % 3600 / 60, rem % 60)
}

/// Faqat sana: "2026-12-11" (kunlik papka nomi uchun, 4-qadam)
pub fn format_date(unix_secs: u64) -> String {
    format_timestamp(unix_secs)[..10].to_string()
}
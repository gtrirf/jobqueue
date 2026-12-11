use job_queue::timefmt::{format_date, format_timestamp};

// config.rs da TZ_OFFSET_SECS = 5 soat (Toshkent, UTC+5)

#[test]
fn unix_epoch_in_tashkent() {
    assert_eq!(format_timestamp(0), "1970-01-01 05:00:00");
}

#[test]
fn known_moment_2026_12_11() {
    // 13:00 UTC = 18:00 Toshkent
    assert_eq!(format_timestamp(1_796_994_000), "2026-12-11 18:00:00");
}

#[test]
fn leap_day_is_handled() {
    // 2000-02-29 00:00 UTC (2000 kabisa yil: 400 ga bo'linadi)
    assert_eq!(format_timestamp(951_782_400), "2000-02-29 05:00:00");
    // 2024-02-29 23:59:59 UTC -> mahalliy 2024-03-01 04:59:59
    assert_eq!(format_timestamp(1_709_251_199), "2024-03-01 04:59:59");
}

#[test]
fn local_midnight_moves_date_forward() {
    // 19:00 UTC = 00:00 Toshkent: sana bir kun oldinga o'tadi
    assert_eq!(format_timestamp(1_797_015_600), "2026-12-12 00:00:00");
    // 1 soniya oldin hali o'sha kun
    assert_eq!(format_timestamp(1_797_015_599), "2026-12-11 23:59:59");
}

#[test]
fn date_only_format() {
    assert_eq!(format_date(1_796_994_000), "2026-12-11");
}

#[test]
fn output_has_fixed_width() {
    // "YYYY-MM-DD HH:MM:SS" = 19 belgi, bir xonali oy/kun/soat nol bilan to'ldiriladi
    assert_eq!(format_timestamp(0).len(), 19);
    assert_eq!(format_timestamp(1_796_994_000).len(), 19);
}
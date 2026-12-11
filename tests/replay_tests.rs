use job_queue::storage::replay;

// Qatorlarni String ro'yxatiga aylantiruvchi yordamchi
fn lines(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

// Bo'sh log: joblar yo'q, keyingi id = 1
#[test]
fn empty_log_gives_no_jobs_and_next_id_one() {
    let (jobs, next_id) = replay(&lines(&[]));
    assert!(jobs.is_empty());
    assert_eq!(next_id, 1);
}

// ADD qilingan job tirik qoladi
#[test]
fn added_job_survives() {
    let (jobs, next_id) = replay(&lines(&["ADD 1 hello"]));
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].id, 1);
    assert_eq!(jobs[0].payload, "hello");
    assert_eq!(jobs[0].attempts, 0);
    assert_eq!(next_id, 2);
}

// Payloaddagi bo'sh joy va vergul saqlanadi
#[test]
fn payload_with_spaces_and_commas_is_preserved() {
    let (jobs, _) = replay(&lines(&["ADD 1 hello, big world"]));
    assert_eq!(jobs[0].payload, "hello, big world");
}

// TAKE attempts ni oshiradi
#[test]
fn take_increases_attempts() {
    let (jobs, _) = replay(&lines(&["ADD 1 a", "TAKE 1", "TAKE 1"]));
    assert_eq!(jobs[0].attempts, 2);
}

// CONFIRM jobni o'chiradi
#[test]
fn confirmed_job_is_removed() {
    let (jobs, _) = replay(&lines(&["ADD 1 a", "TAKE 1", "CONFIRM 1"]));
    assert!(jobs.is_empty());
}

// Faqat tasdiqlangani o'chadi, qolgani tirik
#[test]
fn only_confirmed_job_is_removed() {
    let (jobs, _) = replay(&lines(&["ADD 1 a", "ADD 2 b", "ADD 3 c", "TAKE 2", "CONFIRM 2"]));
    let ids: Vec<u64> = jobs.iter().map(|j| j.id).collect();
    assert_eq!(ids, vec![1, 3]);
}

// Oxirgi job tasdiqlangan bo'lsa ham keyingi id undan keyingisi bo'ladi (id qayta ishlatilmaydi)
#[test]
fn next_id_is_after_highest_id_even_if_confirmed() {
    let (jobs, next_id) = replay(&lines(&["ADD 1 a", "ADD 2 b", "CONFIRM 2"]));
    assert_eq!(jobs.len(), 1);
    assert_eq!(next_id, 3);
}

// Joblar id bo'yicha tartiblangan qaytadi
#[test]
fn jobs_are_returned_in_id_order() {
    let (jobs, _) = replay(&lines(&["ADD 3 c", "ADD 1 a", "ADD 2 b"]));
    let ids: Vec<u64> = jobs.iter().map(|j| j.id).collect();
    assert_eq!(ids, vec![1, 2, 3]);
}

// Buzuq qatorlar, noma'lum buyruq va mavjud bo'lmagan id lar e'tiborsiz qoldiriladi
#[test]
fn garbage_lines_are_ignored() {
    let (jobs, next_id) = replay(&lines(&[
        "", "HELLO", "ADD", "ADD abc x", "TAKE x", "CONFIRM 99", "TAKE 99",
        "ADD 1 ok",
    ]));
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].payload, "ok");
    assert_eq!(next_id, 2);
}

// ---------- DEAD ----------

// DEAD yozuvi jobni o'chiradi (o'lgan job restartdan keyin qaytmaydi)
#[test]
fn dead_job_is_removed() {
    let (jobs, _) = replay(&lines(&["ADD 1 a", "TAKE 1", "TAKE 1", "TAKE 1", "DEAD 1"]));
    assert!(jobs.is_empty());
}

// DEAD faqat o'z jobiga tegadi
#[test]
fn only_dead_job_is_removed() {
    let (jobs, _) = replay(&lines(&["ADD 1 a", "ADD 2 b", "TAKE 1", "DEAD 1"]));
    let ids: Vec<u64> = jobs.iter().map(|j| j.id).collect();
    assert_eq!(ids, vec![2]);
}

// O'lgan job ID si ham qayta ishlatilmaydi
#[test]
fn next_id_is_after_highest_id_even_if_dead() {
    let (jobs, next_id) = replay(&lines(&["ADD 1 a", "ADD 2 b", "DEAD 2"]));
    assert_eq!(jobs.len(), 1);
    assert_eq!(next_id, 3);
}

// Mavjud bo'lmagan id uchun DEAD e'tiborsiz qoldiriladi
#[test]
fn dead_for_unknown_id_is_ignored() {
    let (jobs, _) = replay(&lines(&["ADD 1 a", "DEAD 99", "DEAD x"]));
    assert_eq!(jobs.len(), 1);
}

// Tasdiqlanmagan, lekin o'lmagan job urinishlar soni bilan tiklanadi
#[test]
fn taken_but_not_finished_job_keeps_attempts() {
    let (jobs, _) = replay(&lines(&["ADD 1 a", "TAKE 1", "TAKE 1"]));
    assert_eq!(jobs[0].attempts, 2);
}
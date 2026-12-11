use job_queue::config::{JOB_TIMEOUT, MAX_ATTEMPTS};
use job_queue::queue::{Job, JobQueue};
use std::time::{Duration, Instant};

// add() qaytargan id bilan take() qaytargan job bir xil bo'lishi kerak.
// Birinchi olinishda urinishlar soni 1 bo'ladi.
#[test]
fn add_then_take_returns_same_job() {
    let mut q = JobQueue::new();
    let id = q.add(String::from("hello"));
    let job = q.take().unwrap();

    assert_eq!(job.id, id);
    assert_eq!(job.payload, "hello");
    assert_eq!(job.attempts, 1);
}

// Navbat bo'sh bo'lsa, take() None qaytaradi, xato bermaydi.
#[test]
fn take_from_empty_queue_returns_none() {
    let mut q = JobQueue::new();
    assert_eq!(q.take(), None);
}

// Id'lar 1 dan boshlanib, birma-bir oshib borishi kerak.
#[test]
fn ids_are_unique_and_increasing() {
    let mut q = JobQueue::new();

    assert_eq!(q.add(String::from("a")), 1);
    assert_eq!(q.add(String::from("b")), 2);
    assert_eq!(q.add(String::from("c")), 3);
}

// FIFO: avval qo'shilgan job avval olinadi.
#[test]
fn jobs_are_taken_in_order() {
    let mut q = JobQueue::new();

    let first = q.add(String::from("a"));
    let second = q.add(String::from("b"));

    assert_eq!(q.take().unwrap().id, first);
    assert_eq!(q.take().unwrap().id, second);
}

// Olingan job'ni bir marta confirm qilsa bo'ladi, ikkinchisida xato.
#[test]
fn confirm_works_once_then_fails() {
    let mut q = JobQueue::new();

    let id = q.add(String::from("hello"));
    q.take();

    assert!(q.confirm(id).is_ok());
    assert!(q.confirm(id).is_err());
}

// Mavjud bo'lmagan id'ni confirm qilish xato beradi.
#[test]
fn confirm_unknown_id_fails() {
    let mut q = JobQueue::new();
    assert!(q.confirm(999).is_err());
}

// Hali take qilinmagan (pending) job'ni confirm qilib bo'lmaydi.
#[test]
fn confirm_before_take_fails() {
    let mut q = JobQueue::new();
    let id = q.add(String::from("hello"));

    assert!(q.confirm(id).is_err());
}

// Confirm qilingan job keyin hech qachon qaytib kelmaydi,
// muddat o'tib ketgan bo'lsa ham.
#[test]
fn confirmed_job_is_not_returned_again() {
    let mut q = JobQueue::new();
    let t0 = Instant::now();

    let id = q.add(String::from("hello"));
    q.take_at(t0);
    q.confirm(id).unwrap();

    assert_eq!(q.take_at(t0 + Duration::from_secs(10)), None);
}

// Confirm qilinmagan job muddat o'tgach qaytadi, urinishlar soni oshadi.
#[test]
fn unconfirmed_job_comes_back_after_timeout() {
    let mut q = JobQueue::new();
    let t0 = Instant::now();

    let id = q.add(String::from("hello"));
    q.take_at(t0);

    // 2 soniya: hali muddat o'tmagan
    assert_eq!(q.take_at(t0 + Duration::from_secs(2)), None);

    // 4 soniya: qaytdi
    let job = q.take_at(t0 + Duration::from_secs(4)).unwrap();
    assert_eq!(job.id, id);
    assert_eq!(job.attempts, 2);
}

// Chegara: aynan 3 soniyada job hali qaytmaydi (shart `>`, `>=` emas).
// 3 soniyadan sal oshgach qaytadi.
#[test]
fn timeout_boundary_is_strictly_greater_than_limit() {
    let mut q = JobQueue::new();
    let t0 = Instant::now();

    q.add(String::from("hello"));
    q.take_at(t0);

    assert_eq!(q.take_at(t0 + Duration::from_secs(3)), None);
    assert!(q.take_at(t0 + Duration::from_millis(3001)).is_some());
}

// Qayta urinishda job'ning mazmuni (payload) o'zgarmaydi.
#[test]
fn payload_is_preserved_after_retry() {
    let mut q = JobQueue::new();
    let t0 = Instant::now();

    q.add(String::from("hello"));
    q.take_at(t0);

    let job = q.take_at(t0 + Duration::from_secs(4)).unwrap();
    assert_eq!(job.payload, "hello");
}

// Timeout bo'lgan job navbatning OXIRIGA tushadi (push_back):
// undan oldin kutib turganlar birinchi olinadi.
#[test]
fn timed_out_job_goes_to_back_of_queue() {
    let mut q = JobQueue::new();
    let t0 = Instant::now();
    let t4 = t0 + Duration::from_secs(4);

    let a = q.add(String::from("a"));
    let b = q.add(String::from("b"));
    let c = q.add(String::from("c"));

    assert_eq!(q.take_at(t0).unwrap().id, a); // a olindi, confirm qilinmadi

    // a timeout bo'ldi va oxiriga tushdi: tartib endi b, c, a
    assert_eq!(q.take_at(t4).unwrap().id, b);
    assert_eq!(q.take_at(t4).unwrap().id, c);
    assert_eq!(q.take_at(t4).unwrap().id, a);
}

// Har bir job o'z olingan vaqtidan boshlab alohida hisoblanadi:
// bittasi timeout bo'lsa, ikkinchisiga ta'sir qilmaydi.
#[test]
fn jobs_time_out_independently() {
    let mut q = JobQueue::new();
    let t0 = Instant::now();

    let a = q.add(String::from("a"));
    let b = q.add(String::from("b"));

    assert_eq!(q.take_at(t0).unwrap().id, a);
    assert_eq!(q.take_at(t0 + Duration::from_secs(2)).unwrap().id, b);

    // t=4: a (4 soniya) timeout, b (2 soniya) hali yo'q
    let again = q.take_at(t0 + Duration::from_secs(4)).unwrap();
    assert_eq!(again.id, a);
    assert_eq!(again.attempts, 2);
    assert_eq!(q.take_at(t0 + Duration::from_secs(4)), None);

    // t=6: endi b ham timeout (4 soniya)
    let b_again = q.take_at(t0 + Duration::from_secs(6)).unwrap();
    assert_eq!(b_again.id, b);
    assert_eq!(b_again.attempts, 2);
}

// 3 marta olinib, hech biri confirm qilinmasa, job chetga olinadi
// va navbatga qaytmaydi.
#[test]
fn job_is_set_aside_after_three_attempts() {
    let mut q = JobQueue::new();
    let t0 = Instant::now();
    q.add(String::from("hello"));

    assert_eq!(q.take_at(t0).unwrap().attempts, 1);
    assert_eq!(q.take_at(t0 + Duration::from_secs(4)).unwrap().attempts, 2);
    assert_eq!(q.take_at(t0 + Duration::from_secs(8)).unwrap().attempts, 3);

    // 3-urinish ham confirm qilinmadi: endi qaytmaydi
    assert_eq!(q.take_at(t0 + Duration::from_secs(12)), None);
}

// Chetga olingan job'ni confirm qilib bo'lmaydi: u endi in_progress'da yo'q.
#[test]
fn dead_job_cannot_be_confirmed() {
    let mut q = JobQueue::new();
    let t0 = Instant::now();
    let id = q.add(String::from("hello"));

    q.take_at(t0);
    q.take_at(t0 + Duration::from_secs(4));
    q.take_at(t0 + Duration::from_secs(8));
    q.take_at(t0 + Duration::from_secs(12)); // bu yerda job chetga olinadi

    assert!(q.confirm(id).is_err());
}

// =====================================================================
// v0.3.0 uchun yangi testlar
// =====================================================================

// "t" dan keyin timeout o'tgan payt (chegaradan 1 ms keyin).
// JOB_TIMEOUT o'zgarsa ham, bu testlar sinmaydi.
fn after_timeout(t: Instant) -> Instant {
    t + JOB_TIMEOUT + Duration::from_millis(1)
}

fn job(id: u64, payload: &str, attempts: u8) -> Job {
    Job { id, payload: payload.to_string(), attempts }
}

// ---------- confirm xatosi ----------

// Xato matnida id ko'rinadi (mijoz qaysi id da xato bo'lganini biladi).
#[test]
fn confirm_error_message_contains_the_id() {
    let mut q = JobQueue::new();
    let err = q.confirm(42).unwrap_err();
    assert!(err.contains("42"));
}

// ---------- dead joblar (drain_dead) ----------

// 3 urinishdan keyin job dead ro'yxatiga tushadi va drain_dead uni qaytaradi.
#[test]
fn job_becomes_dead_after_max_attempts() {
    let mut q = JobQueue::new();
    q.add("a".to_string());
    let mut now = Instant::now();

    for i in 0..MAX_ATTEMPTS {
        let job = q.take_at(now).unwrap();
        assert_eq!(job.attempts, i + 1);
        now = after_timeout(now);
    }
    // oxirgi urinishning muddati ham o'tdi: job qaytmaydi, dead ga tushadi
    assert_eq!(q.take_at(now), None);

    let dead = q.drain_dead();
    assert_eq!(dead.len(), 1);
    assert_eq!(dead[0].id, 1);
    assert_eq!(dead[0].attempts, MAX_ATTEMPTS);
}

// drain_dead har bir o'lgan jobni faqat BIR marta beradi (journalga takror DEAD yozilmasligi uchun).
#[test]
fn drain_dead_returns_each_dead_job_only_once() {
    let mut q = JobQueue::new();
    q.add("a".to_string());
    let mut now = Instant::now();
    for _ in 0..MAX_ATTEMPTS {
        q.take_at(now).unwrap();
        now = after_timeout(now);
    }
    q.take_at(now);
    assert_eq!(q.drain_dead().len(), 1);
    assert!(q.drain_dead().is_empty());
}

// Hech kim o'lmagan bo'lsa, drain_dead bo'sh.
#[test]
fn drain_dead_is_empty_when_nothing_died() {
    let mut q = JobQueue::new();
    q.add("a".to_string());
    q.take();
    assert!(q.drain_dead().is_empty());
}

// O'lgan job boshqa joblarni to'smaydi.
#[test]
fn dead_job_does_not_block_other_jobs() {
    let mut q = JobQueue::new();
    q.add("bad".to_string());
    let mut now = Instant::now();
    for _ in 0..MAX_ATTEMPTS {
        q.take_at(now).unwrap();
        now = after_timeout(now);
    }
    q.add("good".to_string());
    let job = q.take_at(now).unwrap();
    assert_eq!(job.payload, "good");
    assert_eq!(q.drain_dead().len(), 1);
}

// ---------- restartdan keyin tiklash (from_jobs) ----------

// Tegilmagan joblar (attempts = 0) pending da kutadi.
#[test]
fn restored_untouched_jobs_wait_in_pending() {
    let mut q = JobQueue::from_jobs(vec![job(1, "a", 0), job(2, "b", 0)], 3);
    assert_eq!(q.take().unwrap().id, 1);
    assert_eq!(q.take().unwrap().id, 2);
}

// Tiklangan next_id yangi joblar uchun ishlatiladi.
#[test]
fn restored_next_id_is_used_for_new_jobs() {
    let mut q = JobQueue::from_jobs(vec![job(1, "a", 0)], 10);
    assert_eq!(q.add("new".to_string()), 10);
}

// Restartdan oldin TAKE qilingan job (attempts > 0) darrov qayta berilmaydi: in_progress da.
#[test]
fn restored_taken_job_is_in_progress_not_pending() {
    let mut q = JobQueue::from_jobs(vec![job(1, "a", 1)], 2);
    assert_eq!(q.take(), None);
}

// Tez qaytgan worker o'z jobini tasdiqlay oladi.
#[test]
fn restored_taken_job_can_still_be_confirmed() {
    let mut q = JobQueue::from_jobs(vec![job(1, "a", 1)], 2);
    assert_eq!(q.confirm(1), Ok(()));
}

// Tasdiqlanmasa, timeoutdan keyin qayta beriladi, urinishlar soni saqlangan.
#[test]
fn restored_taken_job_returns_after_timeout_if_not_confirmed() {
    let mut q = JobQueue::from_jobs(vec![job(1, "a", 1)], 2);
    let later = after_timeout(Instant::now());
    let again = q.take_at(later).unwrap();
    assert_eq!(again.id, 1);
    assert_eq!(again.attempts, 2);
}

// MAX_ATTEMPTS ga yetgan job restartdan keyin 4-marta berilmaydi: dead ga tushadi.
#[test]
fn restored_job_with_max_attempts_dies_instead_of_retrying() {
    let mut q = JobQueue::from_jobs(vec![job(1, "a", MAX_ATTEMPTS)], 2);
    let later = after_timeout(Instant::now());
    assert_eq!(q.take_at(later), None);
    let dead = q.drain_dead();
    assert_eq!(dead.len(), 1);
    assert_eq!(dead[0].id, 1);
}

// pending va in_progress aralashmaydi: faqat tegilmagani darrov beriladi.
#[test]
fn restored_pending_and_in_progress_jobs_do_not_mix() {
    let mut q = JobQueue::from_jobs(vec![job(1, "taken", 1), job(2, "fresh", 0)], 3);
    assert_eq!(q.take().unwrap().id, 2);
    assert_eq!(q.take(), None);
}
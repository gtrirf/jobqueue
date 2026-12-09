use job_queue::queue::JobQueue;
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
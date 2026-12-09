# Job Queue (Rust): dizayn hujjati

Dec 10, 2026 · @Islombek

## Umumiy ko'rinish

Job queue: boshqa dasturlar oddiy matnli TCP ulanish orqali gaplashadigan, Rust'da noldan yozilgan kichik server. U bitta thread'da ishlaydi va faqat standard library'dan foydalanadi.

Uch komanda bor:

- `ADD <payload>`: job qo'shadi
- `TAKE`: navbatdagi job'ni beradi
- `CONFIRM <id>`: job bajarilganini tasdiqlaydi

Olingan, lekin tasdiqlanmagan job 3 soniyadan keyin navbatga qaytadi; 3 urinishdan keyin chetga olinadi va log'ga yoziladi.

Misol: backend ro'yxatdan o'tgan foydalanuvchi uchun tasdiqlash kodini `ADD` bilan navbatga qo'yadi. Worker `TAKE` qilib email yuboradi va `CONFIRM` qiladi. Worker yiqilsa, job timeout'dan keyin yangi urinishga qaytadi.

## Arxitektura

```mermaid
flowchart LR
    Backend["Backend<br/>FastAPI"]
    Worker["Worker<br/>o'zi navbatga boradi"]

    subgraph Server["Rust server, bitta thread"]
        S["server.rs<br/>TCP: qatorni o'qiydi,<br/>javob yozadi"]
        P["protocol.rs<br/>command_parser(line)<br/>Command yoki xato matni"]
        Q["queue.rs<br/>pending: VecDeque (FIFO)<br/>in_progress: HashMap<br/>id → (job, olingan vaqt)"]
        S --> P --> Q
    end

    Backend -- ADD --> S
    Worker -- "TAKE, CONFIRM" --> S
``` 

Backend `ADD`, worker `TAKE` va `CONFIRM` yuboradi; javob shu ulanishda qaytadi. Server har qatorni `command_parser` bilan `Command`ga aylantiradi va `JobQueue` metodini chaqiradi.

## Modullar

Har bir modul bitta ish qiladi, shuning uchun matn formati, tarmoq va navbat mantiqi bir-biriga bog'lanmaydi.

| Modul | Vazifasi | Bilmaydi |
| --- | --- | --- |
| `server.rs` | `TcpListener`, bir qator o'qish, `Command`ga qarab queue'ni chaqirish, javob yozish | komanda matni qanday tahlil qilinishini |
| `protocol.rs` | `command_parser(&str)` matnni `Command`ga (`Add(String)`, `Take`, `Confirm(u64)`) yoki xato matniga aylantiradi | socketni va queue'ni |
| `queue.rs` | `JobQueue`: `add`, `take`, `take_at`, `confirm`, `check_timeout` | matn formatini va socketni |
| `main.rs` | `server::run()` ni ishga tushiradi | navbat va protokol tafsilotlarini |
| `lib.rs` | modullarni e'lon qiladi, shu sabab `tests/` ularni ko'ra oladi | modullarning ichki tuzilishini |
| `tests/` | `queue_tests.rs` | `check_timeout` kabi private funksiyalarni to'g'ridan-to'g'ri (ular `take` orqali sinaladi) |

## Job holatlari

```mermaid
stateDiagram-v2
    [*] --> pending: ADD
    pending --> in_progress: TAKE (attempts += 1)
    in_progress --> Bajarildi: CONFIRM
    in_progress --> pending: 3s o'tdi, attempts < 3
    in_progress --> Chetga_olinadi: 3s o'tdi, attempts = 3 (log yoziladi)
    Bajarildi --> [*]
```

Har `take` `attempts`ni bittaga oshiradi. Timeout alohida timer bilan emas, `take` chaqirilganda `check_timeout` bilan tekshiriladi.

## Ma'lumotlar tuzilmalari va xotira

`Job` uch maydondan iborat: `id: u64`, `payload: String`, `attempts: u8`. `JobQueue` ularni ikki joyda saqlaydi; job qaysi collection'da turgani uning holatini bildiradi, alohida status maydoni yo'q.

| Maydon | Tip | Nega |
| --- | --- | --- |
| `pending` | `VecDeque<Job>` | FIFO: `push_back` bilan qo'shiladi, `pop_front` bilan olinadi, ikkalasi O(1) |
| `in_progress` | `HashMap<u64, (Job, Instant)>` | `confirm` va timeout id bo'yicha topadi, O(1); `Instant` job olingan vaqtni saqlaydi |
| `next_id` | `u64` | keyingi `add` uchun id |

Egalik va xotira:

- `add`: `payload` funksiyaga ko'chib keladi va `Job` ichida `pending`ga tushadi.
- `take`: `pop_front` job'ning egaligini oladi, `attempts` oshiriladi, map'ga `job.clone()` qo'yiladi, asl job javob sifatida qaytadi. Nusxada `payload` matni heap'da qayta ajratiladi.
- `confirm`: `remove` job'ni map'dan egaligi bilan chiqaradi va `_` uni tashlaydi: shu paytda uning heap xotirasi bo'shaydi.
- timeout: `remove` job'ni qaytaradi va u nusxalanmasdan `pending.push_back(job)` bilan ko'chiriladi.

## Protokol

Bir qator bir komanda. Har komanda uchun yangi ulanish ochiladi; server javobni yozgach ulanishni yopadi. Komanda nomi katta-kichik harfga sezgir emas.

| So'rov | Javob |
| --- | --- |
| `ADD <payload>` | job id |
| `TAKE` | `<id> <payload>` yoki `EMPTY` |
| `CONFIRM <id>` | `OK` yoki `ERR <sabab>` |

`ADD` payload'siz, `CONFIRM` son bo'lmagan id bilan va noma'lum komanda `ERR <sabab>` qaytaradi. Javob matnlari vaqtinchalik: ularni mentor bergan format bilan solishtirish kerak.

## Dizayn qarorlari

| Qaror | Sabab |
| --- | --- |
| `pending` va `in_progress` alohida | `take` va `confirm` O(1); job holati collection'ning o'zida, status maydoni ikkinchi marta yozilmaydi |
| `take_at(now)` va `take()` | testlarda "4 soniya o'tdi" deb vaqtni berish mumkin, `sleep` kerak emas; serverda `take()` soatni o'zi o'qiydi |
| Timeout `take` ichida tekshiriladi | alohida timer thread kerak emas, bitta thread yetadi |
| `check_timeout` ikki bosqichda | avval muddati o'tgan id'lar yig'iladi, keyin map'dan olib ko'chiriladi: aylanib turib `remove` qilib bo'lmaydi |
| Timeout bo'lgan job `push_back` | kutib turgan boshqa job'lar to'xtab qolmaydi |
| Chetga olingan job log'ga yoziladi | `id`, `payload`, `attempts` yo'qolmaydi |
| Parser va queue alohida | parser tarmoqsiz, queue matnsiz sinaladi; format o'zgarsa faqat `protocol.rs` o'zgaradi |
| Bir komanda, bir ulanish | bitta thread'li server boshqa mijozlarni ochiq ulanish bilan to'smaydi |
| Payload oxiridagi probellar saqlanadi | faqat qator oxiri (`\r`, `\n`) va qator boshidagi probellar olib tashlanadi |

## Ochiq qismlar va cheklovlar

- Faylga yozish (restartdan keyin hech narsa yo'qolmasligi) bu hujjat yozilgan paytda hali yozilmagan. U `storage.rs`da rejalashtirilgan va har bir `add`, `take`, `confirm` o'zgarishini qamrab olishi kerak.
- Bir nechta mijozni bir vaqtda xizmat qilish ixtiyoriy: `Arc<Mutex<JobQueue>>` faqat `server.rs`da paydo bo'ladi, `queue.rs` o'zgarmaydi.
- Timeout 3 soniya `check_timeout` ichida yozilgan; undan uzoq ishlaydigan worker'ning job'i qaytib, qayta beriladi va uning kech `CONFIRM`i `Err` oladi.
- `confirm` job'ni id bo'yicha topadi, kim olganini tekshirmaydi: job boshqa worker'ga qayta berilgan bo'lsa, kech kelgan `CONFIRM` o'sha claim'ni o'chiradi.
- Bir vaqtda bir nechta job timeout bo'lsa, ularning `pending`ga tushish tartibi aniq emas (`HashMap` tartibi tasodifiy).
- `server.rs`dagi `unwrap()`lar mijoz uzilganda yoki port band bo'lganda dasturni to'xtatadi; ularni xato ishlovi bilan almashtirish kerak.

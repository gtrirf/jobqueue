# job_queue

A small job queue server written in Rust, using only the standard library.
Other programs talk to it over a plain text TCP connection. It runs on a single thread,
writes every change to a journal file so nothing is lost when the server is restarted,
and keeps a separate, human-readable event log.

## Commands

One line is one command. A connection stays open: send a command, read one line of reply,
send the next command. Close the connection when you are done.
Command names are case-insensitive.

| Command | Meaning | Reply |
|---|---|---|
| `ADD <text>` | Add a job. The text may contain spaces. | the new job id, e.g. `1` |
| `TAKE` | Take the oldest waiting job. | `<id> <text>`, or `EMPTY` if nothing is waiting |
| `CONFIRM <id>` | Confirm that a taken job is done. | `OK`, or `ERR <reason>` |
| `FAIL <id>` | Report that a taken job failed, so it can be tried again right away. | `OK`, or `ERR <reason>` |

Anything that cannot be understood (unknown command, `ADD` without text, `CONFIRM` or `FAIL`
without a number) gets a reply that starts with `ERR`.

Try it with two terminals:

```bash
# terminal 1
cargo run                      # prints a banner and listens on 127.0.0.1:8837

# terminal 2
nc 127.0.0.1 8837
ADD send email                 # 1
TAKE                           # 1 send email
CONFIRM 1                      # OK
TAKE                           # EMPTY
```

## How jobs move

```
ADD  -> pending --TAKE--> in_progress --CONFIRM--> done (removed)
                 ^               |
                 |               +--FAIL, or no CONFIRM within 3 seconds
                 |               |
                 +---------------+  (attempts < 3: goes back to the end of the queue)
                                 |
                                 +-> attempts = 3: dead (set aside, written to the journal)
```

- Jobs are taken in the order they were added (FIFO).
- A taken job that is not confirmed within 3 seconds comes back to the end of the queue.
  `FAIL <id>` does the same immediately, without waiting.
- A job is handed out at most 3 times. After the third unsuccessful try it is dead and
  is never handed out again.
- The timeout is checked when the next `TAKE` arrives, there is no background timer.

Delivery is *at least once*: a job can be handed out again if its worker is slow or dies,
so workers should be safe to run twice for the same job.

## Persistence

Two files are written, and they have different jobs.

**`restore.journal`** is used to rebuild the queue after a restart. Every change of state is
appended as one line:

```
ADD 1 send email
TAKE 1
CONFIRM 1
DEAD 2
```

- Failed commands, empty `TAKE`s and `FAIL` do not change the state that matters for recovery,
  so they are not written. (`FAIL` goes to the event log.)
- On startup the server reads the journal from the top and replays it:
  `ADD` creates a job, `TAKE` counts an attempt, `CONFIRM` and `DEAD` remove the job.
  Broken lines are skipped.
- A job that was taken but not confirmed before the restart is put back as *in progress*
  (its attempt count is kept). A worker that comes back quickly can still `CONFIRM` it;
  otherwise it returns to the queue after the normal timeout.
- Job ids are never reused: the next id is the highest id found in the journal plus one.

**`events.log`** is for people. Every command and every error is written with a date and time:

```
timestamp=2026-12-12 01:50:11 [ADD] [id = 14] [payload = hello]
timestamp=2026-12-12 01:50:14 [TAKE] [id = 14]
timestamp=2026-12-12 01:50:26 [DEAD] [id = 14] [attempts = 3] [payload = hello]
```

It is never read back by the server, so deleting it cannot lose any jobs.

## Configuration

Fixed values live in `src/config.rs`: host, port, file names, the 3 second timeout,
the limit of 3 tries and the time zone offset used in the event log.
Changing them needs a rebuild.

## Project layout

| File | Job |
|---|---|
| `src/main.rs` | starts the server |
| `src/server.rs` | TCP listener, reads lines, writes replies, writes journal and event log |
| `src/protocol.rs` | turns a text line into a `Command` or an error message |
| `src/queue.rs` | the queue itself: `add`, `take`, `confirm`, `fail`, timeouts, retries, dead jobs |
| `src/storage.rs` | appending to a file, reading it back, `replay` |
| `src/config.rs` | fixed values (host, port, paths, timeout, attempts) |
| `src/timefmt.rs` | Unix time to a readable date and time (std only) |
| `src/banner.rs` | startup banner |
| `tests/` | protocol, queue, storage, replay, time and TCP integration tests |

`JobQueue` knows nothing about files or sockets, which keeps it easy to test.
Time is passed in through `take_at(now)`, so timeout tests do not need to sleep.

## Run and test

```bash
cargo run          # listens on 127.0.0.1:8837, journal: ./restore.journal, events: ./events.log
cargo test         # unit and integration tests; TCP tests use a free port and their own files
```

## Known limitations

- One client is served at a time. A connection that stays open and idle blocks all others.
  Several threads (with a shared, locked queue) are the next step.
- `restore.journal` and `events.log` only grow. Archiving, daily event folders and
  cleaning old files are planned.
- A job that dies is written to the journal when the next `TAKE` or `FAIL` arrives,
  because timeouts are checked lazily.
- A late `CONFIRM` from a slow worker can remove the claim of another worker that took the same job.
- `unwrap()` is still used for most I/O errors, so a failing disk can stop the server.
- Reply texts other than the ones listed above (`EMPTY`, `OK`, `ERR ...`) may change.

## License

MIT, see the [LICENSE](LICENSE) file.
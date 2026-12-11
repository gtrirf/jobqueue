# job_queue

A small job queue server written in Rust, using only the standard library.
Other programs talk to it over a plain text TCP connection. It runs on a single thread
and writes every change to a log file, so nothing is lost when the server is restarted.

## Commands

One line is one command. The server reads one command per connection, answers with one line
and closes the connection. Command names are case-insensitive.

| Command | Meaning | Reply |
|---|---|---|
| `ADD <text>` | Add a job. The text may contain spaces. | the new job id, e.g. `1` |
| `TAKE` | Take the oldest waiting job. | `<id> <text>`, or `EMPTY` if nothing is waiting |
| `CONFIRM <id>` | Confirm that a taken job is done. | `OK`, or `ERR <reason>` |

Anything that cannot be understood (unknown command, `ADD` without text, `CONFIRM` without a number)
gets a reply that starts with `ERR`.

Try it with two terminals:

```bash
# terminal 1
cargo run                      # listening: 8837

# terminal 2
echo "ADD send email" | nc 127.0.0.1 8837     # 1
echo "TAKE"           | nc 127.0.0.1 8837     # 1 send email
echo "CONFIRM 1"      | nc 127.0.0.1 8837     # OK
echo "TAKE"           | nc 127.0.0.1 8837     # EMPTY
```

## How jobs move

```
ADD  -> pending --TAKE--> in_progress --CONFIRM--> done (removed)
                 ^               |
                 |  no CONFIRM within 3 seconds
                 +---------------+  (attempts < 3: goes back to the end of the queue)
                                 |
                                 +-> attempts = 3: set aside (printed to stderr)
```

- Jobs are taken in the order they were added (FIFO).
- A taken job that is not confirmed within 3 seconds comes back to the end of the queue.
- A job is handed out at most 3 times. After the third unconfirmed try it is set aside.
- The timeout is checked when the next `TAKE` arrives, there is no background timer.

Delivery is *at least once*: a job can be handed out again if its worker is slow or dies,
so workers should be safe to run twice for the same job.

## Persistence

Every change that really happened is appended as one line to `restore.journal`:

```
ADD 1 send email
TAKE 1
CONFIRM 1
```

- Failed commands and empty `TAKE`s change nothing, so they are not written.
- On startup the server reads `restore.journal` from the top and replays it:
  `ADD` creates a job, `TAKE` counts an attempt, `CONFIRM` removes the job.
  Broken lines are skipped.
- Jobs that were taken but not confirmed before the restart go back to the waiting queue
  (their attempt count is kept). Confirmed jobs do not come back.
- Job ids are never reused: the next id is the highest id found in the log plus one.

## Project layout

| File | Job |
|---|---|
| `src/main.rs` | starts the server |
| `src/server.rs` | TCP listener, reads one line, writes one reply, logs changes |
| `src/protocol.rs` | turns a text line into a `Command` or an error message |
| `src/queue.rs` | the queue itself: `add`, `take`, `confirm`, timeouts, retries |
| `src/storage.rs` | appending to the log, reading it back, `replay` |
| `tests/` | protocol, queue, storage, replay and TCP integration tests |
| `src/config.rs` | fixed values: host, port, journal path, timeout, max attempts |
| `src/lib.rs` | declares the modules so tests can use them |

`JobQueue` knows nothing about files or sockets, which keeps it easy to test.
Time is passed in through `take_at(now)`, so timeout tests do not need to sleep.

## Run and test

```bash
cargo run          # listens on 127.0.0.1:8837, log file: ./restore.journal
cargo test         # unit and integration tests; TCP tests use a free port and their own log file
```

## Known limitations

- The 3 second timeout and the limit of 3 tries are constants in `src/config.rs`, not read from a file or command line.
- A job that is set aside is not written to the log yet, so after a restart it comes back
  and is tried again.
- A late `CONFIRM` from a slow worker can remove the claim of another worker that took the same job.
- `restore.journal` only grows. There is no compaction or archiving yet.
- One client is served at a time, and `unwrap()` is still used for I/O errors,
  so a broken connection can stop the server.
- Reply texts other than the ones listed above (`EMPTY`, `OK`, `ERR ...`) may change.

## License

MIT, see the [LICENSE](LICENSE) file.
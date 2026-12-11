# Debugging

Two tools make a running app inspectable without clicking around: a run script
with filtered logs, and an opt-in loopback HTTP channel an agent (or you) can
query and drive.

## Run with filtered logs

```sh
scripts/run-debug.sh              # debug build
scripts/run-debug.sh --release    # release build
scripts/run-debug.sh --all        # show every stderr line, not just [amuseic]
```

The script builds the app, then runs it with `AMUSEIC_DEBUG_PORT` set and
`stderr` teed to `target/amuseic-debug-<timestamp>.log`. The terminal shows
only `[amuseic]` lines; the full log keeps ffmpeg, Qt, and playback noise.

Log lines look like `[amuseic][INFO][library-sync] song traversal attempt 1`.
Useful scopes: `library-sync`, `page`, `router`, `auth`, `debug`.

## Control channel

With `AMUSEIC_DEBUG_PORT` set (the script defaults it to `4789`), the app binds
`127.0.0.1` only and accepts one JSON request per connection. Without the
variable nothing listens. `scripts/amuseic-debug` wraps it:

```sh
scripts/amuseic-debug state
scripts/amuseic-debug navigate /library/songs
scripts/amuseic-debug search "scaredy cat" --scope library
scripts/amuseic-debug find "scaredy cat"
scripts/amuseic-debug library
scripts/amuseic-debug songs --offset 0 --limit 100
scripts/amuseic-debug log 100
```

Endpoints, if you prefer raw `curl`:

| Route | Effect |
| --- | --- |
| `GET /state` | route path/kind/title, loading, error, shelf and track counts, `library_sync_state`, snapshot size/generation |
| `POST /navigate {"path": "..."}` | routes the app through the same `Router.navigate` the UI uses |
| `POST /search {"term": "...", "scope": "library"}` | navigates to a search route |
| `GET /songs?offset=&limit=` | fetches one Songs window and reports count and elapsed time |
| `GET /library` | in-memory snapshot facts plus the on-disk snapshot path and age |
| `GET /library/find?q=` | filters the current snapshot with the same token matching search uses |
| `GET /log?n=` | recent log lines from the in-process ring buffer |

`/navigate` and `/search` return `503` until the QML bridge registers its Qt
thread, which happens during startup.

## Diagnosing a library that will not populate

1. `scripts/amuseic-debug state` — if `library_sync_state` stays `building`
   and `snapshot` is `null`, the traversal is running or retrying.
2. `scripts/amuseic-debug log 100` — look for `song traversal attempt`,
   `song traversal finished`, or the error each attempt hit.
3. `scripts/amuseic-debug library` — a completed traversal leaves
   `library-songs-*.json` in the app support directory; check its `age_secs`.
4. `scripts/amuseic-debug find "scaredy cat"` — if the snapshot has the song,
   search must show it; if not, the snapshot is stale or incomplete.

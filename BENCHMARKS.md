# Rust and Blood compared

Measured on 2026-12-23 on an Apple silicon Mac with 12 cores, busy with other work (load 70 to 340).
The programs therefore ran in turn, and the tables give CPU time and instructions, which other work
disturbs little; wall times are the best or only ones seen. Rust 1.100.0 with thin LTO and one codegen
unit, commit `1e5e3b4`; Blood 0.0.19, release.

## Building and testing

| | Rust | Blood |
|---|---:|---:|
| Clean release build of both programs, wall | 149 s | 52 s |
| The same, CPU | 209 s | 99 s |
| Type check after a one-line change in the library, wall | 3.3 to 4.1 s | 2.7 to 3.3 s |
| Release build of `pocket` after such a change, wall | 69 to 78 s | 2 to 11 s |
| All tests, built and run from nothing, wall | 123 s (470 tests) | 65 s (398 tests then, 414 now) |
| `pocket` | 5.4 MB | 3.8 MB |
| `pocket-tray` | 4.1 MB | 2.3 MB |

A clean Rust build compiles its dependencies too; the Blood version has almost none. The type check
costs Rust 1.1 s of CPU and Blood 7.2 s, which it spreads over the cores. Blood's `dev` branch at
`724f2119` reuses what it proved before: 0.87 s, where 0.0.19 took 6.3 s in the same session.

## Running

Instructions, in millions. Both versions gave the same results in every workload.

| Workload | Rust | Blood | Blood / Rust |
|---|---:|---:|---:|
| Parse 16 messages | 0.018 | 0.014 | 0.80 |
| SHA-256 of 14.4 MB | 22.6 | 22.5 | 0.99 |
| Repair an hour of audio, as it is | 1640 | 60 | 0.04 |
| Repair, with Rust's quadratic line fixed | 57 | 59 | 1.05 |
| Decide what to download, 100 recordings all here | 29.1 | 26.7 | 0.92 |
| Sync 9.6 MB from the simulated device | 1108 | 460 | 0.42 |
| `pocket --version` | 44.0 | 35.0 | 0.80 |
| `pocket config show` | 45.3 | 36.5 | 0.81 |
| `pocket agent status --json` | 46.3 | 36.9 | 0.80 |
| `pocket repair` on that hour | 1831 | 234 | 0.13 |

- **Repair** is not a difference between the languages. After each cut `remove_duplicates` in Rust's
  `repair.rs` goes through every frame since the start of the file (`starts.retain(|&s| s < y)`), where
  this version drops frames from the end. `starts.truncate(starts.partition_point(|&s| s < y))` does the
  same in Rust and makes them equal.
- **Sync** says little about real use: over Bluetooth both wait for the radio. Much of Rust's time is
  tokio's simulated clock asking the kernel for events.
- An empty process costs about 10 million instructions.

The menu bar apps, looking for a device that is not there: 14 MB (Rust) and 13 MB (Blood) of memory,
and about 0.02 s of CPU in 30 s for either.

### Memory

Peak footprint in MB, median of three to five runs, taking turns.

| | Rust | Blood |
|---|---:|---:|
| Menu bar app, connected to a Pocket for 20 s after a fresh start | 15 | 15 |
| `pocket --version` | 2.9 | 2.0 |
| `pocket config show` | 3.0 | 2.3 |
| `pocket agent status` | 3.0 | 2.4 |
| `pocket list`, through the app | 21.9 | 21.0 |
| Parse messages | 2.0 | 1.2 |
| SHA-256 of 14.4 MB held in memory | 15.5 | 14.9 |
| Decide what to download | 2.3 | 1.4 |
| Sync 9.6 MB from the simulated device, three times | 18.2 | 15.1 |
| Repair an hour of audio (about 30 MB before it starts) | 33.0 | 46.1 |

The Blood app stayed at 15 MB for two minutes when left alone, and was at 27 MB after a few minutes in
which its menu and a dialog had been used. The Rust app has not been measured after such use.

## A real Pocket

At -62 dBm, reading only. Every download was complete and the same, byte for byte. "Before" is this
version as first written, "now" with the two changes below; medians of six rounds in rotating order.

| Downloading 35 s of audio | Rust | Before | Now |
|---|---:|---:|---:|
| Connect a second time and log in | 2.1 s | 2.6 s | 1.4 s |
| Transfer, and close the connection | 4.2 s | 4.2 s | 4.4 s |
| All of it | 10.4 s | 10.9 s | 9.9 s |

The rest is mostly the wait for the Pocket to advertise, 0 to 3 s at random. Four downloads of 19
minutes of audio took Rust 83, 83, 84 and 122 s, and this version, before the changes, 81, 86, 98 and
98 s. For one of them Rust used 2.5 s of CPU and this version 1.7 s.

- **The permission.** Asking macOS for the Bluetooth permission takes 15 to 30 ms, and this version did
  before every scan. That was enough to miss the first advertisement after a connection and wait 0.6 s
  for the next. It now asks only while the adapter is not known to be on.
- **Discovery.** Both versions looked up every service and descriptor of the device, 1.08 s a
  connection. This version now looks up only the Pocket's service, 0.42 s, and 0.06 s more to subscribe.

## The language

`language-bench/` has 16 small kernels in both languages. Nanoseconds an item, best of four or five;
Blood is `dev` at `724f2119`.

| Kernel | Rust | Blood | Blood / Rust |
|---|---:|---:|---:|
| Sort 1M pairs with a comparison (`sort_by`) | 21 | 201 | 9.6 |
| Sort 1M `u64` (`sort`) | 16 | 48 to 62 | 3 to 4 |
| The same with `sort-integers.patch` | 16 | 6 | 0.4 |
| Sort 200k structs by text | 12 | 25 | 2.1 |
| Match on 1M enums | 4.8 | 5.9 | 1.2 |
| Loops, matrix product, CRC, recursion | | | 0.8 to 1.1 |
| Build text, count words, make structs | | | 0.5 to 0.7 |
| Look up in a map (Rust's default hash resists attacks and is slower) | 36 | 8 | 0.2 |

A comparison given as a closure is called through a pointer. The same library sort with the comparison
known when compiling takes half the time (`language-bench/blood/spec`): 98 ns against 195 for 1M pairs,
and 21 against 46 for `sort_unstable`. `sort_by_key` avoids it, and takes 13 to 15 ns.

## Again

```sh
blood build pocket_bench.main -o build/bench
# in a copy of the Rust repository, with bench/rust/bench.rs as crates/pocket-voice-recorder/examples/bench.rs
cargo build --release --example bench --features simulator -p pocket-voice-recorder
python3 bench/compare.py RUST_BENCH build/bench parse:100000:3 repair:5:3 sha256:5:3 plan:300:2 sync:3:3
```

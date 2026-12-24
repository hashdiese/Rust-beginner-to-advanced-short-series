# Rust beginner to advanced short series

Standalone Rust code from the **HASHDIESE Rust beginner to advanced short series** — short,
beginner-friendly videos that teach one Rust concept per day.

This repository holds **only the Rust code** from each day's lesson. It is organized day by day:
every lesson has its own folder (`day-NNN/`, matching the day number), and no video, audio, script,
caption, thumbnail or Remotion/render code is published here. New days are added as new folders in
the same repository.

Verified with the stable toolchain: `rustc 1.90.0 (1159e78c4 2025-09-14)` · `cargo 1.90.0 (840b83a10 2025-07-30)`.

## Repository structure

```text
.
├── README.md
├── day-001/                # Why Rust exists? — memory safety checked by the compiler
│   ├── broken.rs           # rejected by rustc with error[E0502]
│   └── fixed.rs            # the fix: use top before pushing → prints 10
├── day-002/                # What makes Rust different — ownership: move vs clone
│   ├── broken.rs           # rejected by rustc with error[E0382]
│   └── fixed.rs            # the fix: use t, or clone() → prints Rust twice
├── day-003/                # Installing Rust with rustup
│   └── main.rs             # prints Rust is ready.
└── day-004/                # The Rust toolchain: rustc and Cargo
    ├── main.rs             # standalone file: rustc main.rs → ./main
    ├── Cargo.toml          # Cargo package manifest
    └── src/
        └── main.rs         # the same program as a Cargo package: cargo run
```

- `day-001/` and `day-002/` contain two versions of the lesson example: `broken.rs` is the failing
  code shown in the video (it is **meant** to be rejected by the compiler), and `fixed.rs` is the
  corrected version.
- `day-004/` is both a standalone file (`main.rs`) and a Cargo package (`Cargo.toml` +
  `src/main.rs`). Run `cargo run` inside `day-004/`.

## Lessons

### Day 1 — Why Rust exists?

Rust exists to give you speed **and** safety: the compiler catches memory bugs before your program
even runs. The example takes a reference to the first score, then tries to grow the vector while
that reference is still in use:

```bash
cd day-001
rustc --edition 2024 broken.rs
# error[E0502]: cannot borrow `scores` as mutable because it is also borrowed as immutable

rustc --edition 2024 fixed.rs && ./fixed
# 10
```

The fix: use `top` before pushing (`println!("{top}");` comes before `scores.push(40);`).

### Day 2 — What makes Rust different

Ownership: every value has one owner. Assigning a `String` **moves** it — the old name can no
longer be used — while `clone()` copies the data so both names stay usable.

```bash
cd day-002
rustc --edition 2024 broken.rs
# error[E0382]: borrow of moved value: `s`

rustc --edition 2024 fixed.rs && ./fixed
# Rust
# Rust
```

`broken.rs` prints the moved-from `s`, which the compiler rejects. The fix shown in the video is to
print `t` (the new owner) — `fixed.rs` also calls `s.clone()` so `{t}` and `{s}` both print `Rust`.

### Day 3 — Installing Rust with rustup

With the toolchain installed, one tiny program confirms `rustc` works:

```bash
cd day-003
rustc --edition 2024 main.rs && ./main
# Rust is ready.
```

### Day 4 — The Rust toolchain: rustc and Cargo

One three-line program, compiled two ways.

**1. Compile directly with `rustc`** — `day-004/main.rs`:

```bash
cd day-004
rustc --edition 2024 main.rs && ./main
# Hello, Rust!
```

`rustc main.rs` writes the binary next to the source and prints nothing on success.

**2. Build and run the same code with Cargo** — `day-004/Cargo.toml` + `day-004/src/main.rs`:

```bash
cd day-004
cargo run
#    Compiling hello v0.1.0 (<path>/day-004)
#     Finished `dev` profile [unoptimized + debuginfo] target(s) in <time>
#      Running `target/debug/hello`
# Hello, Rust!
```

Cargo calls `rustc` for you (it does not replace it). It expects the binary's entry file at
`src/main.rs` and `Cargo.toml` in the project folder.

**Common slip:** `cargo run main.rs` does not compile `main.rs` — everything after `cargo run`
becomes a command-line argument to your program (`Running \`target/debug/hello main.rs\``). This
example ignores its arguments, so it still prints `Hello, Rust!`. Run `cargo run` with no file name
inside `day-004/`.

## Notes

- Examples were compiled and run with `rustc 1.90.0` / `cargo 1.90.0` (edition 2024). On Windows the
  binaries are `fixed.exe` / `main.exe` instead of `./fixed` / `./main`.
- `target/` directories and `Cargo.lock` are not committed — `cargo run` creates them locally.

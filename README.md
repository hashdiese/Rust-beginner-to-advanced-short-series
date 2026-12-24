# Rust beginner to advanced short series

Standalone Rust code from the HASHDIESE Rust beginner-to-advanced short series.

## Lesson 4 — The Rust toolchain: `rustc` and Cargo

One three-line program, shown in the lesson in two forms.

### 1. Compile directly with `rustc`

`main.rs` is a standalone source file:

```bash
rustc main.rs     # writes the binary ./main (main.exe on Windows); no output on success
./main            # Hello, Rust!
```

### 2. Build and run the same code with Cargo

`Cargo.toml` + `src/main.rs` form a Cargo package (the layout `cargo new hello` creates).
Cargo invokes `rustc` for the build and then runs the binary:

```bash
cargo run         # Compiling ... → Running `target/debug/hello` → Hello, Rust!
```

Cargo expects the binary's entry file at `src/main.rs` and `Cargo.toml` in the project folder.

### Common slip

```bash
cargo run main.rs
```

Everything after `cargo run` is passed to **your program** as command-line arguments, so
`main.rs` is not compiled — the program runs as `target/debug/hello main.rs` and still prints
`Hello, Rust!` because this example does not read its arguments. Run `cargo run` (no file name)
inside the folder that holds `Cargo.toml`.

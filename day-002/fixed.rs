// The fix from the video: use `t`, or call `clone()` to keep both names usable.
fn main() {
    let s = String::from("Rust");
    let t = s.clone(); // clone() copies the data instead of moving it
    println!("{t}"); // prints Rust
    println!("{s}"); // both names stay usable
}

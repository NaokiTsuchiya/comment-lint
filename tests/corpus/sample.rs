#![allow(dead_code)]
//! The crate.
//!
//! More about it.

// A note below the first code.

/// Adds one.
///
/// # Panics
///
/// On overflow.
pub fn add(value: u8) -> u8 {
    // SAFETY: the caller must check
    // the upper bound
    value + 1 // one more
}

const TIMEOUT: u64 = 30; // must stay below 60
const NAME: &str = "sample"; // name
const DEBUG: bool = false; // flag
const TEXT: &str = r#"
// not a comment
"#;

/* block */
struct Limits {
    /** Smallest. */
    min: u8,
    //// not a doc comment
    max: u8,
}

// one
// two
// three
fn print() {
    println!("http://localhost"); // TODO raise
}

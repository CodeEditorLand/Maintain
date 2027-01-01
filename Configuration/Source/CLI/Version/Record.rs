//! # CLI::Version::Record: the whole identity record as one JSON object
//!
//! ## Contract
//!
//! - `Const`: the whole identity record as one JSON object, from
//!   `LAND_BUILD_IDENTITY_JSON`.

/// The whole identity record this binary was built from, as one JSON object.
///
/// A constant is the only thing that survives into the artifact: emitting
/// `cargo:rustc-env` makes a value available to compilation, and reading it
/// here is what puts the bytes in the binary. `--version` shows twelve
/// characters of the key inside it; this is the record those characters name.
pub const Const: &str = env!("LAND_BUILD_IDENTITY_JSON");

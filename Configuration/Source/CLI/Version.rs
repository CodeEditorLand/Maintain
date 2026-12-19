//! # CLI::Version: the identity this binary was built with
//!
//! ## Contract
//!
//! - `Identity`: the version string `--version` prints, from
//!   `LAND_BUILD_IDENTITY`.
//! - `Record`: the whole identity record as one JSON object, from
//!   `LAND_BUILD_IDENTITY_JSON`.
//! - `MUST` both values be compile-time constants with no runtime read
//!   (mechanism: `env!`).
//! - Refuses a binary without an identity: a missing variable is a compile
//!   error (mechanism: `env!`).
//!
//! ## Limits
//!
//! - Does not format or validate either value; the build script produces the
//!   strings and `Identity::Render` owns their shape.
//!
//! Because: `clap`'s bare `version` attribute expands to
//! `env!("CARGO_PKG_VERSION")`, so both profiles answered `0.0.1`; the
//! constant sits in the CLI layer because the identity context is also
//! compiled into the build script, where this variable would be absent.

/// The version string `--version` prints after the program name.
pub const Identity:&str = env!("LAND_BUILD_IDENTITY");

/// The whole identity record this binary was built from, as one JSON object.
///
/// A constant is the only thing that survives into the artifact: emitting
/// `cargo:rustc-env` makes a value available to compilation, and reading it
/// here is what puts the bytes in the binary. `--version` shows twelve
/// characters of the key inside it; this is the record those characters name.
pub const Record:&str = env!("LAND_BUILD_IDENTITY_JSON");

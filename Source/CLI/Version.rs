//! # CLI::Version: the identity this binary was built with
//!
//! ## What this is
//!
//! One constant: the console projection the build script emitted, embedded at
//! compile time as `LAND_BUILD_IDENTITY`.
//!
//! ## Why it exists
//!
//! `clap`'s bare `version` attribute expands to `env!("CARGO_PKG_VERSION")`, so
//! both profiles answered `0.0.1` and no consumer could tell two programs
//! apart. The constant is the replacement value, and it sits in the CLI layer
//! rather than in `Identity` because the identity context is compiled into the
//! build script too - where `env!("LAND_BUILD_IDENTITY")` would read the build
//! script's own environment and fail.
//!
//! ## What it refuses
//!
//! - A fallback: a missing variable is a compile error, so a binary that cannot
//!   state its identity is never produced.
//! - A second source: the string is whatever `Identity::Render` produced at
//!   build time, and nothing here formats a version of its own.
//! - A runtime read: the value is a constant, so `--version` never touches a
//!   repository, a file or the clock.

/// The version string `--version` prints after the program name.
pub const Identity:&str = env!("LAND_BUILD_IDENTITY");

/// The whole identity record this binary was built from, as one JSON object.
///
/// A constant is the only thing that survives into the artifact: emitting
/// `cargo:rustc-env` makes a value available to compilation, and reading it
/// here is what puts the bytes in the binary. `--version` shows twelve
/// characters of the key inside it; this is the record those characters name.
pub const Record:&str = env!("LAND_BUILD_IDENTITY_JSON");

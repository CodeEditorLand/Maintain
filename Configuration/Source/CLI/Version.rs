//! # CLI::Version: the identity this binary was built with
//!
//! ## Contract
//!
//! - `Identity::Const`: the version string `--version` prints, from
//!   `LAND_BUILD_IDENTITY`.
//! - `Record::Const`: the whole identity record as one JSON object, from
//!   `LAND_BUILD_IDENTITY_JSON`.
//! - `MUST` both values be compile-time constants with no runtime read
//!   (mechanism: `env!`).
//! - Refuses a binary without an identity: a missing variable is a compile
//!   error (mechanism: `env!`).
//!
//! ## Limits
//!
//! - Does not format or validate either value; the build script produces the
//!   strings and `Identity::Render::Fn` owns their shape.
//!
//! Because: `clap`'s bare `version` attribute expands to
//! `env!("CARGO_PKG_VERSION")`, so both profiles answered `0.0.1`; the
//! constant sits in the CLI layer because the identity context is also
//! compiled into the build script, where this variable would be absent.
//!
//! Schema index: declares `Identity` and `Record`; each leaf owns one constant.

pub mod Identity;

pub mod Record;

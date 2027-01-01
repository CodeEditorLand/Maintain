//! # CLI::Version::Identity: the version string `--version` prints
//!
//! ## Contract
//!
//! - `Const`: the version string `--version` prints, from
//!   `LAND_BUILD_IDENTITY`.

/// The version string `--version` prints after the program name.
pub const Const: &str = env!("LAND_BUILD_IDENTITY");

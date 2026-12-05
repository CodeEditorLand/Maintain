
//! # Build::CLI: the configuration-driven build sub-CLI
//!
//! ## What this is
//!
//! The driver behind `Maintain Build`: load `land-config.json`, then build
//! one profile, list the profiles, show one, validate one, or resolve one
//! into its environment.
//!
//! ## Why it exists
//!
//! The build has its own parser (`CLI::Build`) because its flags describe a
//! profile rather than the tree. The driver is separate from that parser so
//! the flag spellings and the work they trigger have one owner each.
//!
//! ## What it refuses
//!
//! - A second parser: the argument set is `CLI::Build::Struct`.
//! - A second dispatcher: the verbs are `CLI::Build::Verb::Enum`.
//! - A silent profile: an unknown name lists the ones the file declares.
//!
//! Schema index: `CLI` declares the configuration-driven build driver.

pub mod Run;

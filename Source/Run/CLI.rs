
//! # Run::CLI: the configuration-driven run sub-CLI
//!
//! ## What this is
//!
//! The driver behind `Maintain Run`: load `land-config.json`, then run one
//! profile, list the profiles, show one, validate one, or resolve one into
//! its environment.
//!
//! ## Why it exists
//!
//! The run has its own parser because its flags describe a profile rather
//! than the tree. The driver is separate from that parser so the flag
//! spellings and the work they trigger have one owner each.
//!
//! ## What it refuses
//!
//! - A second parser: the argument set is `CLI::Run::Argument::Struct`.
//! - A second dispatcher: the verbs are `CLI::Run::Verb::Enum`.
//! - A silent profile: an unknown name lists the ones the file declares.
//!
//! Schema index: `CLI` declares the configuration-driven run driver.

pub mod Run;

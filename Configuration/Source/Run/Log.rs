//! # Run::Log: the run's status lines
//!
//! ## What this is
//!
//! The eight line writers the run uses: the banner, the success, failure and
//! warning lines, the start and completion lines, and the hot-reload and
//! watch status lines.
//!
//! ## Why it exists
//!
//! A wrapper greps these lines. One writer per line means the text has one
//! owner, so a caller cannot invent a second spelling of the banner or of the
//! completion sentence.
//!
//! ## What it refuses
//!
//! - A rewritten line: the text and the colour are the contract.
//! - A logger: each line is a record, so it prints whether or not a log backend
//!   was ever configured. The Console is the surface that reads state; these lines
//!   are the run's own account of itself.
//!
//! Schema index: `Log` declares its child modules.

pub mod Complete;

pub mod Failure;

pub mod Header;

pub mod HotReload;

pub mod Start;

pub mod Success;

pub mod Warning;

pub mod Watch;

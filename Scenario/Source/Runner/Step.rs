//! # Scenario::Runner::Step: step input, assertion, Git, log and path helpers
//!
//! ## Contract
//!
//! - `Input`: step argument and override readers plus environment and path-list
//!   parsers.
//! - `Assertion`: typed assertion arguments, outcome evaluation, outcome
//!   writing and observer readiness.
//! - `Git`: named Git fixture lookup and post-action observation.
//! - `Path`: run-scoped log and run directory paths and file-name sanitization.
//! - `Locate_Log::Fn`: runs the log locate step and stores its artifacts.
//! - `Truncate_Text::Fn`: bounds text to a character limit.
//!
//! ## Limits
//!
//! - Each helper is owned by its leaf; no state beyond `State` and `Context`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Assertion;

pub mod Git;

pub mod Input;

pub mod Locate_Log;

pub mod Path;

pub mod Truncate_Text;

//! # Run::Lifecycle::Log::Line: the lifecycle lines of a run
//!
//! ## Contract
//!
//! - `Schema index`: declares `Complete` (the completion line), `Failure`
//!   (the error line), `Start` (the start line) and `Success` (the success
//!   line).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Complete;

pub mod Failure;

pub mod Start;

pub mod Success;

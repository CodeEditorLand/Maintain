//! # Run::Process::Shutdown: the shutdown path
//!
//! ## What this is
//!
//! The one place a run says it is stopping, and where a child-process
//! cleanup would go.
//!
//! ## What it refuses
//!
//! - A rewritten text: the sentence is the contract.

use ::Evidential::Word;

use crate::Runtime::Report;

/// Clean up and stop the development run.
pub fn Fn() { Report::Line(Word::Note, &["Shutting down run process..."]); }

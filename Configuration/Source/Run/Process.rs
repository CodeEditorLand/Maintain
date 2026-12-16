//! # Run::Process: the development process
//!
//! ## What this is
//!
//! The orchestration that resolves the environment, validates it, prints the
//! header, decides the command, starts the development server, and the
//! shutdown path beside it.
//!
//! ## Why it exists
//!
//! The steps are ordered and each one depends on the previous: the profile
//! decides the environment, the environment decides the validation, and the
//! validation decides whether a command runs at all. Keeping them in one
//! place makes that order the only order.
//!
//! ## What it refuses
//!
//! - A second resolution: the environment is merged once.
//! - A silent partial run: the first failure propagates.
//! - A guessed command: the caller states it, or the profile kind does.
//!
//! Schema index: `Process` declares the development process.

pub mod Orchestrate;

pub mod Shutdown;

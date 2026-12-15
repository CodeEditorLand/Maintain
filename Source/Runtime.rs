//! # Runtime: the error type, the process seam and the root resolver
//!
//! ## What this is
//!
//! The three facts every verb shares: how a failure is spelled, how an
//! external program is started, and which directory the Land root is.
//!
//! ## Why it exists
//!
//! A verb that invents its own error type, spawns its own child, or guesses
//! a relative path is a verb nobody can audit. Keeping all three here means
//! the process seam is one place to instrument and the root is resolved
//! once.
//!
//! ## What it refuses
//!
//! - A second spawn site: every external program goes through
//!   `Runtime::Command`.
//! - A second error type: a verb returns `Runtime::Error::Result::Type`.
//! - A working-directory assumption: `Runtime::Root::Resolve` finds the
//!   directory that owns `Policy.json`.
//!
//! Schema index: `Runtime` declares the error type, the process seam and the
//! root resolver.

pub mod Command;

pub mod Error;

pub mod Pool;

pub mod Report;

pub mod Root;

pub mod Project;

pub mod Walk;

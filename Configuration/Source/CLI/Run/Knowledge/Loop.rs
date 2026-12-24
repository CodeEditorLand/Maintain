//! # CLI::Run::Knowledge::Loop: handlers that run the learning loop
//!
//! ## Contract
//!
//! - Declares the loop handlers: `Corpus`, `Dispatch`, `Eval`, `Explore`,
//!   `Mine` and `Tick`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only router; each leaf owns one
//!   `CLI::Verb::Enum` arm.

pub mod Corpus;

pub mod Dispatch;

pub mod Eval;

pub mod Explore;

pub mod Mine;

pub mod Tick;

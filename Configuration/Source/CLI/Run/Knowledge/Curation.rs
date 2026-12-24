//! # CLI::Run::Knowledge::Curation: handlers that curate candidates and artefacts
//!
//! ## Contract
//!
//! - Declares the curation handlers: `Ignore`, `Pages`, `Place`, `Promote`,
//!   `Review` and `Triage`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only router; each leaf owns one
//!   `CLI::Verb::Enum` arm.

pub mod Ignore;

pub mod Pages;

pub mod Place;

pub mod Promote;

pub mod Review;

pub mod Triage;

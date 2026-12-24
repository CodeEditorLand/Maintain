//! # Intake::File: the build-script file helpers
//!
//! ## Contract
//!
//! - `WriteIfChanged`, `GeneratorSource`, `Walk`, `Read` and `Absolute`: the
//!   atomic write, the generator source digest, the recursive file walk and the
//!   environment reads.
//!
//! ## Limits
//!
//! - One category router of `Intake`; each leaf owns one function.

pub mod Absolute;

pub mod GeneratorSource;

pub mod Read;

pub mod Walk;

pub mod WriteIfChanged;

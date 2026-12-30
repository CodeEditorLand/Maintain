//! # Format::Program: external program passes of the format pass
//!
//! ## Contract
//!
//! - Category router: declares the external program passes of the format pass
//!   leaves.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

pub mod Python;

pub mod Rust;

pub mod Shell;

pub mod TypeScript;

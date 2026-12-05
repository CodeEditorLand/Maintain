//! # Build::Environment: the variables a bundle carries
//!
//! ## What this is
//!
//! The variables the build injects into a bundle's environment, and the
//! name of the one variable it forwards to its child.
//!
//! ## Why it exists
//!
//! A double-clicked `.app` inherits no shell, so the dev-control switches
//! have to travel inside the bundle. One collector means the plist and the
//! child process cannot carry different sets.
//!
//! ## What it refuses
//!
//! - A build-time flag in the bundle: the collector drops the ones that mean
//!   nothing at runtime.
//! - A second name: each variable is spelled once.
//! - A renamed variable: the names are the shipped contract.
//!
//! Schema index: `Environment` declares the bundle environment.

pub mod Cocoon;

pub mod Plist;

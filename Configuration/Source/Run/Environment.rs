//! # Run::Environment: the run's environment
//!
//! ## What this is
//!
//! The four-layer environment merge, the validator, and the queries a run
//! asks of the result: the workbench, the debug flag, the hot-reload and
//! watch switches, the display rendering and the run-variable filter.
//!
//! ## Why it exists
//!
//! A run's environment is assembled from the template, the shell, the
//! profile and the command line, in that order, and every reader of the
//! result must agree about the order. One context means the merge and its
//! queries sit together and the order is stated once.
//!
//! ## What it refuses
//!
//! - A second merge: the order is the code.
//! - A renamed variable: every literal is the shipped name.
//! - A silent default: the template layer supplies every default a run has.
//!
//! Schema index: `Environment` declares the run's environment surface.

pub mod Debug;

pub mod Filter;

pub mod Format;

pub mod HotReload;

pub mod Resolve;

pub mod Validate;

pub mod Watch;

pub mod Workbench;

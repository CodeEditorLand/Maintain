//! # Run: one development run
//!
//! ## What this is
//!
//! Everything a development run needs: the standalone entry that reads the
//! run switches, its argument set, the resolved run configuration, the
//! fallback values, the error enum, the logger, the environment merge, the
//! profile resolution, the process handling, and the configuration-driven
//! sub-CLI.
//!
//! ## Why it exists
//!
//! A run is one transaction: it resolves a profile into an environment,
//! starts the development server, and hands it the terminal until it exits.
//! Keeping the pieces under one context means the printed header, the merged
//! environment and the command that runs cannot disagree.
//!
//! ## What it refuses
//!
//! - A second resolution: the environment is merged once, in the stated order,
//!   then applied.
//! - A renamed contract: the development command, the environment variable
//!   names, the hot-reload flags and every printed line keep their spelling.
//! - A silent dry run: `--DryRun` stops before the child process.
//!
//! Schema index: `Run` declares the pieces of one development run.

pub mod Argument;

pub mod CLI;

pub mod Config;

pub mod Environment;

pub mod Error;

pub mod Execute;

pub mod Fallback;

pub mod Log;

pub mod Process;

pub mod Profile;

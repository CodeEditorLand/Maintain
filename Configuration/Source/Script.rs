//! # Script: the environment and release scripts and their closed sets
//!
//! ## What this is
//!
//! The script context: the six scripts the `Script` command can run, the
//! five actions the `Profile` script accepts, the dispatcher that honours
//! `--DryRun` once for all of them, and the six modules that do the work.
//!
//! ## Why it exists
//!
//! Every one of these scripts was a shell helper the build sourced before
//! it ran: the profile selector, the tier environment, the output-cache
//! marker, the generated-artefact wipe, the telemetry capture and the
//! bundle signer. Each asked one question about the same tree, and each
//! needed the same two things: the root, and the answer to whether this run
//! may touch the disk.
//!
//! Naming both closed sets here is what makes the parser accept exactly
//! what the dispatcher handles. `Verb` is the operation and `Action` is the
//! second word `Profile` takes, and neither has a catch-all, so an unknown
//! word is a parse error rather than a silent no-op.
//!
//! ## What it refuses
//!
//! - Behaviour: the root holds declarations, so no script body lives here.
//! - A second list: the dispatcher matches both enums exhaustively.
//! - A dry run that writes: every arm receives the flag and decides with it,
//!   and the arm that would write returns before the write.
//! - A second spawn site: the arms reach programs through their own modules,
//!   which reach `Runtime::Command`.
//!
//! Schema index: `Script` declares the script context of the crate.

pub mod Action;

pub mod Capture;

pub mod Clean;

pub mod Environment;

pub mod Marker;

pub mod Profile;

pub mod Run;

pub mod Sign;

pub mod Verb;

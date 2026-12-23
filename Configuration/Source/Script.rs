//! # Script: the environment and release scripts and their closed sets
//!
//! ## Contract
//!
//! - `Schema index:` declares the script context: the two closed sets (`Verb`,
//!   `Action`), the dispatcher (`Run`) and the eight script modules (`Profile`,
//!   `Environment`, `Marker`, `Clean`, `Capture`, `Sign`, `Notarize`,
//!   `Updater`).
//! - `MUST` keep the parser's closed sets and the dispatcher's arms the same:
//!   `Verb::Enum` and `Action::Enum` have no catch-all variant.
//! - `MUST` pass `--DryRun` to every script arm, so each module decides with it
//!   and a dry run writes nothing.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the scripts.
//! - Does not route external programs here: each script module reaches
//!   `Runtime::Command` through its own path.

pub mod Action;

pub mod Capture;

pub mod Clean;

pub mod Environment;

pub mod Marker;

pub mod Notarize;

pub mod Profile;

pub mod Run;

pub mod Sign;

pub mod Updater;

pub mod Verb;

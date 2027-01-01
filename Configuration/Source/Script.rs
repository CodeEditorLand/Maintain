//! # Script: the environment and release scripts and their closed sets
//!
//! ## Contract
//!
//! - `Schema index:` declares the script context: the two closed sets (`Verb`,
//!   `Action`), the dispatcher (`Run`) and the eight script modules (`Profile`,
//!   `Environment`, `Marker`, `Clean`, `Capture`, `Sign`, `Notarize`,
//!   `Updater`).
//! - `MUST` keep the parser's closed sets and the dispatcher's arms the same:
//!   `Verb::Enum` and `Action::ContractActionEnum` have no catch-all variant.
//! - `MUST` pass `--DryRun` to every script arm, so each module decides with it
//!   and a dry run writes nothing.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the scripts.
//! - Does not route external programs here: each script module reaches
//!   `Runtime::Command` through its own path.

pub mod Build;

pub mod Command;

pub mod Contract;

pub mod Release;

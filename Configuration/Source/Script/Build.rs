//! # Script::Build: the scripts that prepare a build
//!
//! ## Contract
//!
//! - `Schema index`: declares `Capture` (record one telemetry event over
//!   HTTP), `Clean` (wipe every generated artefact), `Environment` (resolve
//!   the tier environment and merge the product) and `Marker` (clean the
//!   output cache when the profile changed).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Capture;

pub mod Clean;

pub mod Environment;

pub mod Marker;

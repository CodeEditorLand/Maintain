//! # CodegenOutput::Output::Tier::Constants: the Tier producer and skeleton constants
//!
//! ## Contract
//!
//! - `Schema index`: declares `Producer`, `Skeleton`, `ResolutionMarker` and
//!   `TierSentinel`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Constants` declares the Tier constants.

pub mod Producer;

pub mod ResolutionMarker;

pub mod Skeleton;

pub mod TierSentinel;

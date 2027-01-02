//! # Build::Coordinator::Outcome::Error: why a run request did not complete successfully
//!
//! ## Contract
//!
//! - `Struct`: why a run request did not complete successfully, carrying the
//!   typed `Kind`, the failing `Stage` when known and the `Message`.
//! - `Closed` and `Dropped`: the closed-session and dropped-request
//!   constructors used by `Handle::Run_In_Mode`.
//! - `ImplDisplay`: `std::fmt::Display` writes the message verbatim.
//!
//! ## Limits
//!
//! - The error is a value; it never unwinds and carries no cause chain.

/// Why a run request did not complete successfully.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	pub Kind: Error_Kind,

	pub Stage: Option<Stage_Kind>,

	pub Message: String,
}

pub mod Closed;

pub mod Dropped;

pub mod ImplDisplay;

use crate::Build::Coordinator::Vocabulary::{
    Error_Kind::Enum as Error_Kind,
    Stage_Kind::Enum as Stage_Kind,
};

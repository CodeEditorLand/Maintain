//! # Build::Coordinator::Plan::Stage_Spec: one stage row of a Plan

/// One stage row of a `Plan`: its kind, its display name (the plan step id or
/// a short label) and an optional per-stage deadline override.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	pub Kind: Stage_Kind,

	pub Name: String,

	/// Per-stage deadline; `None` uses `Options::Timeout`.
	pub Timeout: Option<Duration>,
}

pub mod New;
pub mod With_Timeout;

use std::time::Duration;

use crate::Build::Coordinator::Vocabulary::Stage_Kind::Enum as Stage_Kind;

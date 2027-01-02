//! # Build::Coordinator::Outcome::Record: one bounded outcome-ledger row

/// One bounded outcome-ledger row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	pub Run: u64,

	pub Generation: u64,

	pub Plan_Key: String,

	pub Scope: Record_Scope,

	pub Stage: Option<Stage_Kind>,

	pub Index: Option<usize>,

	pub Name: String,

	pub Op: Option<RequestKey>,

	pub Outcome: Record_Kind,

	pub Detail: Option<String>,

	pub Duration_Ms: u64,
}

use ::Reactor::RequestKey;

use crate::Build::Coordinator::Vocabulary::{
    Record_Kind::Enum as Record_Kind,
    Record_Scope::Enum as Record_Scope,
    Stage_Kind::Enum as Stage_Kind,
};

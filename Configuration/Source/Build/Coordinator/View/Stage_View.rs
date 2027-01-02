//! # Build::Coordinator::View::Stage_View: one stage as seen through Snapshot and Subscribe

/// One stage as seen through `Handle::Snapshot()` / `Handle::Subscribe()`.
/// `Kind` is the coordinator lifecycle kind and `Name` is the caller's plan
/// step id (a `Build::Order` stage id for Legacy, a procedure step id for
/// Export).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	pub Index: usize,

	pub Kind: Stage_Kind,

	pub Name: String,

	pub State: Stage_State,

	/// The generational operation key once the stage started; `None` while
	/// pending or skipped.
	pub Op: Option<RequestKey>,

	pub Detail: Option<String>,

	pub Duration_Ms: Option<u64>,
}

use ::Reactor::RequestKey;

use crate::Build::Coordinator::Vocabulary::{
    Stage_Kind::Enum as Stage_Kind,
    Stage_State::Enum as Stage_State,
};

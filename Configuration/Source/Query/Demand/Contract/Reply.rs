//! # Query::Demand::Contract::Reply: one answered question

/// One answered question.
#[derive(Debug, Serialize)]
pub struct Struct {

	/// The reply schema identifier, `Land.Development.QueryReply/0`.
	pub Schema:&'static str,

	/// The reply status, `Candidate` for a lowering.
	pub Status:&'static str,

	/// The Element named by the Require document.
	pub Element:String,

	/// The name of the demand being answered.
	pub Demand:String,

	/// The pinned upstream commit ID, lowercased.
	pub Revision:String,

	/// The lowered behavioral projection.
	pub Projection:Projection,
}

use serde::Serialize;

use crate::Derive::Editor::Project::Contract::Projection::Struct as Projection;

//! # ToolsCore::PruneIncremental::Candidate::As_Container: wrap one Candidate row as a Notice row
//!
//! ## Contract
//!
//! - `As_Container`: the former `impl Candidate` method verbatim.
//!
//! ## Limits
//!
//! - One leaf of `Candidate`.

impl super::Struct::Struct {
	/// Wraps this cleanup candidate as one canonical Container row.
	pub fn As_Container(&self) -> CandidateContainer {
		CandidateContainer::From_Body(
			format!("PruneCandidate:{}:{}", self.Kind, self.Name),
			self.clone(),
		)
	}
}


use super::Type::Type as CandidateContainer;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;

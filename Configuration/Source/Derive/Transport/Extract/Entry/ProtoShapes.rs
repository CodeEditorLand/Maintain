//! # Derive::Transport::Extract::Entry::ProtoShapes: Read the `rpc <Shape>(` names of the generated proto.
//!
//! ## Contract
//!
//! - `Fn`: read the `rpc <Shape>(` names of the generated proto.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Transport::Extract::Entry`; the parent module owns
//!   the shared contract.

/// Read the `rpc <Shape>(` names of the generated proto.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the proto is unreadable.
pub fn Fn(LandRoot:&Path) -> Type<Vec<String>> {
	let Text = Read(LandRoot, VineProtoPath)?;

	let mut Out:Vec<String> = Vec::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		let Some(Rest) = Trimmed.strip_prefix("rpc ") else {
			continue;
		};

		let Some(Name) = Rest.split('(').next() else {
			continue;
		};

		let Name = Name.trim();

		if !Name.is_empty() {
			Out.push(Name.to_string());
		}
	}

	Ok(Out)
}

use std::path::Path;

use crate::Derive::Transport::Extract::Path::VineProto::Const as VineProtoPath;
use crate::Derive::Transport::Extract::Source::Read::Fn as Read;
use crate::Runtime::Error::Result::Type;

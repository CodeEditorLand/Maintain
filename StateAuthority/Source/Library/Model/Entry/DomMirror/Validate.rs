//! # StateAuthority::Model::Entry::DomMirror::Validate: validate one DomMirror row

/// Validates one DomMirror row: Channel are required.
pub fn Fn(Body: &DomMirror) -> Result<(), String> {
	if Body.Channel.trim().is_empty() {
		return Err(format!("state-authority DomMirror: Channel are required"));
	}

	Ok(())
}

use crate::Model::Entry::DomMirror::Struct::Struct as DomMirror;

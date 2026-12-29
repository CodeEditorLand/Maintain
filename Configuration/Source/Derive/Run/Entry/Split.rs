//! # Derive::Run::Entry::Split: Split one `path:Type` dependency argument.
//!
//! ## Contract
//!
//! - `Fn`: Split one `path:Type` dependency argument.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Run::Entry`; the parent module owns the shared
//!   contract.

/// Split one `path:Type` dependency argument.
pub(crate) fn Fn(
	Written:&str,
) -> ::Generator::Runtime::Error::Result::Type<(String, String)> {
	match Written.rsplit_once(':') {
		Some((Path, Type)) if !Path.is_empty() && !Type.is_empty() => {
			Ok((Path.to_string(), Type.to_string()))
		},

		_ => {
			Err(::Generator::Runtime::Error::Enum::Refused(format!(
				"Derive: `--Dependency {Written}` is not `path:Type`"
			)))
		},
	}
}

use std::path::{Path, PathBuf};

use ::Derive::Editor::{
	Extract,
	Project::{
		Contract::{
			Fingerprint::Struct as Fingerprint,
			SourceIdentity::Struct as SourceIdentity,
			Span::Struct as Span,
		},
		Expression::{
			Expression::Enum as Expression,
			Instruction::Enum as Instruction,
		},
		Model::Type::Struct as Type,
	},
};

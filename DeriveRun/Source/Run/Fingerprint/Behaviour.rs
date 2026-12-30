//! # DeriveRun::Run::Fingerprint::Behaviour: The digest of what the projection does, with position excluded.
//!
//! ## Contract
//!
//! - `Fn`: The digest of what the projection does, with position excluded.
//!
//! ## Limits
//!
//! - One leaf of `DeriveRun::Run::Fingerprint`; the parent module owns the shared
//!   contract.

/// The digest of what the projection does, with position excluded.
///
/// Spans are zeroed first: moving a member down a file changes where it sits,
/// not what it does, and a consumer must not rebuild for that.
pub fn Fn(Type:&[Type]) -> u64 {
	let mut Quiet = Type.to_vec();

	for Each in &mut Quiet {
		Each.Span = Span { End:0, Start:0 };

		for One in &mut Each.Operation {
			One.Span = Span { End:0, Start:0 };
		}
	}

	match serde_json::to_vec(&Quiet) {
		Ok(Bytes) => Digest(&Bytes),

		Err(_) => 0,
	}
}

use ::DeriveEditor::Editor::{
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

use crate::{
	Run::Fingerprint::Digest::Fn as Digest,
};

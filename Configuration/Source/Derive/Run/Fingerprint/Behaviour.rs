//! # Derive::Run::Fingerprint::Behaviour: The digest of what the projection does, with position excluded.
//!
//! ## Contract
//!
//! - `Fn`: The digest of what the projection does, with position excluded.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Run::Fingerprint`; the parent module owns the shared contract.

/// The digest of what the projection does, with position excluded.
///
/// Spans are zeroed first: moving a member down a file changes where it sits,
/// not what it does, and a consumer must not rebuild for that.
pub(crate) fn Fn(Type:&[Type]) -> u64 {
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

use crate::Derive::Editor::Extract;
use crate::Derive::Editor::Project::Expression::Expression::Enum as Expression;
use crate::Derive::Editor::Project::Contract::Fingerprint::Struct as Fingerprint;
use crate::Derive::Editor::Project::Expression::Instruction::Enum as Instruction;
use crate::Derive::Editor::Project::Contract::SourceIdentity::Struct as SourceIdentity;
use crate::Derive::Editor::Project::Contract::Span::Struct as Span;
use crate::Derive::Editor::Project::Model::Type::Struct as Type;

use crate::Derive::Run::Fingerprint::Digest::Fn as Digest;

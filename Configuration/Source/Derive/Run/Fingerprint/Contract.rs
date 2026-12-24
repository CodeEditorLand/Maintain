//! # Derive::Run::Fingerprint::Contract: The digest of what the projection declares, with bodies excluded.
//!
//! ## Contract
//!
//! - `Fn`: The digest of what the projection declares, with bodies excluded.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Run::Fingerprint`; the parent module owns the shared contract.

/// The digest of what the projection declares, with bodies excluded.
pub(crate) fn Fn(Type:&[Type]) -> u64 {
	let mut Written = Hosted::Text::Builder::Struct::New();

	for Each in Type {
		Written.Text(&Each.Name);

		Written.Char('|');

		for One in &Each.Field {
			Written.Text(&One.Name);

			Written.Char(':');

			Written.Text(&One.Type);

			Written.Char(',');
		}

		for One in &Each.Operation {
			Written.Text(&One.Name);

			Written.Char('(');

			for Two in &One.Parameter {
				Written.Text(&Two.Type);

				Written.Char(',');
			}

			Written.Text(")->");

			Written.Text(&One.Return);

			Written.Char(';');
		}

		for One in &Each.Variant {
			Written.Text(&One.Name);

			Written.Char('=');

			Written.Text(&One.Value.to_string());

			Written.Text(M!(One.Text.as_deref() |> Default));

			Written.Char(',');
		}
	}

	Digest(Written.Finish().as_bytes())
}

use crate::Derive::Editor::Extract;
use crate::Derive::Editor::Project::Expression::Expression::Enum as Expression;
use crate::Derive::Editor::Project::Contract::Fingerprint::Struct as Fingerprint;
use crate::Derive::Editor::Project::Expression::Instruction::Enum as Instruction;
use crate::Derive::Editor::Project::Contract::SourceIdentity::Struct as SourceIdentity;
use crate::Derive::Editor::Project::Contract::Span::Struct as Span;
use crate::Derive::Editor::Project::Model::Type::Struct as Type;

use crate::Derive::Run::Fingerprint::Digest::Fn as Digest;

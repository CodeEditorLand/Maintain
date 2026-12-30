//! # DeriveRun::Run::Fingerprint::Contract: The digest of what the projection declares, with bodies excluded.
//!
//! ## Contract
//!
//! - `Fn`: The digest of what the projection declares, with bodies excluded.
//!
//! ## Limits
//!
//! - One leaf of `DeriveRun::Run::Fingerprint`; the parent module owns the shared
//!   contract.

/// The digest of what the projection declares, with bodies excluded.
pub fn Fn(Type:&[Type]) -> u64 {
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

//! # Derive::Run::Analyse::Named: Every type name one projected type mentions.
//!
//! ## Contract
//!
//! - `Fn`: Every type name one projected type mentions.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Run::Analyse`; the parent module owns the shared
//!   contract.

/// Every type name one projected type mentions.
pub(crate) fn Fn(Type:&Type) -> BBTreeSet<String> {
	let mut Written:Vec<String> = Vec::new();

	for Each in &Type.Field {
		Written.push(Each.Type.clone());
	}

	for Each in &Type.Operation {
		for One in &Each.Parameter {
			Written.push(One.Type.clone());
		}

		Written.push(Each.Return.clone());

		match &Each.Delegate {
			Some(Base) => {
				Written.push(Base.clone());
			},

			None => {},
		}

		for One in Each.Body.iter().flatten() {
			Walk(One, &mut Written);
		}
	}

	Written.iter().map(|Each| Bare(Each)).collect()
}

use bbtree::unsync::BBTreeSet;
use ::Derive::Editor::Extract;
use ::Derive::Editor::Project::Contract::Fingerprint::Struct as Fingerprint;
use ::Derive::Editor::Project::Contract::SourceIdentity::Struct as SourceIdentity;
use ::Derive::Editor::Project::Contract::Span::Struct as Span;
use ::Derive::Editor::Project::Expression::Expression::Enum as Expression;
use ::Derive::Editor::Project::Expression::Instruction::Enum as Instruction;
use ::Derive::Editor::Project::Model::Type::Struct as Type;
use crate::Derive::Run::Analyse::Bare::Fn as Bare;
use crate::Derive::Run::Analyse::Walk::Fn as Walk;

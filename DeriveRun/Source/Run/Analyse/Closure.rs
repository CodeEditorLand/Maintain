//! # DeriveRun::Run::Analyse::Closure: The dependency types one projection actually needs, transitively.
//!
//! ## Contract
//!
//! - `Fn`: The dependency types one projection actually needs, transitively.
//!
//! ## Limits
//!
//! - One leaf of `DeriveRun::Run::Analyse`; the parent module owns the shared
//!   contract.

/// The dependency types one projection actually needs, transitively.
///
/// A plan carries the types its own type names. A dependency the primary never
/// mentions is redundant knowledge, and a redundant type that cannot be lowered
/// fails the consumer's build for a reason unrelated to what was asked for -
/// which is what a module's unrelated imports produce.
pub fn Fn(Primary:&[Type], Known:&[Type]) -> Vec<Type> {
	let mut Needed:BBTreeSet<String> = BBTreeSet::new();

	for Each in Primary {
		Needed.extend(Named(Each));
	}

	loop {
		let Before = Needed.len();

		for Each in Known {
			if Needed.contains(&Each.Name) {
				Needed.extend(Named(Each));
			}
		}

		match Needed.len() > Before {
			true => {},

			false => break,
		}
	}

	Known.iter().filter(|Each| Needed.contains(&Each.Name)).cloned().collect()
}

use bbtree::unsync::BBTreeSet;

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
	Run::Analyse::Named::Fn as Named,
};

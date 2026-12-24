//! # Derive::Run::Analyse::Closure: The dependency types one projection actually needs, transitively.
//!
//! ## Contract
//!
//! - `Fn`: The dependency types one projection actually needs, transitively.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Run::Analyse`; the parent module owns the shared contract.

/// The dependency types one projection actually needs, transitively.
///
/// A plan carries the types its own type names. A dependency the primary never
/// mentions is redundant knowledge, and a redundant type that cannot be lowered
/// fails the consumer's build for a reason unrelated to what was asked for -
/// which is what a module's unrelated imports produce.
pub(crate) fn Fn(Primary:&[Type], Known:&[Type]) -> Vec<Type> {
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

use crate::Derive::Editor::Extract;
use crate::Derive::Editor::Project::Expression::Expression::Enum as Expression;
use crate::Derive::Editor::Project::Contract::Fingerprint::Struct as Fingerprint;
use crate::Derive::Editor::Project::Expression::Instruction::Enum as Instruction;
use crate::Derive::Editor::Project::Contract::SourceIdentity::Struct as SourceIdentity;
use crate::Derive::Editor::Project::Contract::Span::Struct as Span;
use crate::Derive::Editor::Project::Model::Type::Struct as Type;

use crate::Derive::Run::Analyse::Named::Fn as Named;

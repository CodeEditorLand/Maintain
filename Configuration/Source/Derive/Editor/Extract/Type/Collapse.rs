//! # Derive::Editor::Extract::Type::Collapse: The carried type one reference name denotes, applying the interface
//!
//! ## Contract
//!
//! - `Fn`: The carried type one reference name denotes, applying the interface
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Type`; the parent module owns the
//!   shared contract.

/// The carried type one reference name denotes, applying the interface
/// collapse.
///
/// `IPosition` names `Position` because the interface and the class project to
/// one owned struct. The rule holds for a dependency's interface too: `Range`
/// declares `IPosition` parameters without owning the type.
pub(crate) fn Fn(Name:&str, Selected:&str, Known:&[Type]) -> String {

	let Bare = Name.strip_prefix('I').unwrap_or(Name);

	match (Bare == Selected || Known.iter().any(|Each| Each.Name == Bare))

		&& Bare.len() < Name.len()

	{
		true => Bare.to_string(),

		false => Name.to_string(),
	}
}

use crate::Derive::Editor::{
	Lower,
	Parse,
	Project::{
		Contract::{
			Diagnostic::Struct as Diagnostic,
			Fingerprint::Struct as Fingerprint,
			GeneratorIdentity::Struct as GeneratorIdentity,
			Module::Struct as Module,
			Projection::Struct as Projection,
			SourceIdentity::Struct as SourceIdentity,
			Span::Struct as Span,
		},
		Expression::{
			Expression::Enum as Expression,
			Instruction::Enum as Instruction,
		},
		Model::{
			Field::Struct as Field,
			Operation::Struct as Operation,
			OperationKind::Enum as OperationKind,
			Parameter::Struct as Parameter,
			Service::Struct as Service,
			Type::Struct as Type,
			Variant::Struct as Variant,
		},
	},
};

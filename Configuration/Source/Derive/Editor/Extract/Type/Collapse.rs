//! # Derive::Editor::Extract::Type::Collapse: The carried type one reference name denotes, applying the interface
//!
//! ## Contract
//!
//! - `Fn`: The carried type one reference name denotes, applying the interface
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Type`; the parent module owns the shared contract.

use crate::Derive::Editor::Lower;
use crate::Derive::Editor::Parse;
use crate::Derive::Editor::Project::Contract::Diagnostic::Struct as Diagnostic;
use crate::Derive::Editor::Project::Expression::Expression::Enum as Expression;
use crate::Derive::Editor::Project::Model::Field::Struct as Field;
use crate::Derive::Editor::Project::Contract::Fingerprint::Struct as Fingerprint;
use crate::Derive::Editor::Project::Contract::GeneratorIdentity::Struct as GeneratorIdentity;
use crate::Derive::Editor::Project::Expression::Instruction::Enum as Instruction;
use crate::Derive::Editor::Project::Contract::Module::Struct as Module;
use crate::Derive::Editor::Project::Model::Operation::Struct as Operation;
use crate::Derive::Editor::Project::Model::OperationKind::Enum as OperationKind;
use crate::Derive::Editor::Project::Model::Parameter::Struct as Parameter;
use crate::Derive::Editor::Project::Contract::Projection::Struct as Projection;
use crate::Derive::Editor::Project::Model::Service::Struct as Service;
use crate::Derive::Editor::Project::Contract::SourceIdentity::Struct as SourceIdentity;
use crate::Derive::Editor::Project::Contract::Span::Struct as Span;
use crate::Derive::Editor::Project::Model::Type::Struct as Type;
use crate::Derive::Editor::Project::Model::Variant::Struct as Variant;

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

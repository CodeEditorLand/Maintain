//! # DeriveEditor::Editor::Extract::Type::Collapse: the carried type one reference name denotes, applying the interface collapse
//!
//! ## Contract
//!
//! - `Fn`: the carried type one reference name denotes, applying the
//!   interface collapse.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Type`; the parent module owns
//!   the shared contract.

/// The carried type one reference name denotes, applying the interface
/// collapse.
///
/// `IPosition` names `Position` because the interface and the class project to
/// one owned struct. The rule holds for a dependency's interface too: `Range`
/// declares `IPosition` parameters without owning the type.
pub fn Fn(Name: &str, Selected: &str, Known: &[Type]) -> String {
	let Bare = Name.strip_prefix('I').unwrap_or(Name);

	match (Bare == Selected || Known.iter().any(|Each| Each.Name == Bare))
		&& Bare.len() < Name.len()
	{
		true => Bare.to_string(),

		false => Name.to_string(),
	}
}

use crate::Editor::Project::Model::Type::ProjectModelRow as Type;

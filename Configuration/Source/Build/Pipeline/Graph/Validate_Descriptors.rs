//! # Build::Pipeline::Graph::Validate_Descriptors: Validates the semantic stage
//! descriptor table: one row per Stage in declaration order, unique non-empty
//! ID/Label/Owner/Command/Green/Red, unique non-empty
//! Inputs/Outputs/Owner_Inputs selectors, every Dependency a declared stage
//! with no self-dependency and no cycle, and every Container projection valid
//! through the Kind validation hook.

/// Validates the semantic stage descriptor table: one row per Stage in
/// declaration order, unique non-empty ID/Label/Owner/Command/Green/Red, unique
/// non-empty Inputs/Outputs/Owner_Inputs selectors, every Dependency a declared
/// stage with no self-dependency and no cycle, and every Container projection
/// valid through the Kind validation hook.
///
/// # Errors
///
/// Returns the first violated descriptor invariant.
pub fn Fn() -> Result<(), String> {
	let Descriptors = Stage_Descriptors;

	if Descriptors.len() != All_Stages.len() {
		return Err(format!(
			"stage descriptors: {} rows for {} stages",
			Descriptors.len(),
			All_Stages.len()
		));
	}

	for (Index, Descriptor) in Descriptors.iter().enumerate() {
		if Descriptor.Stage != All_Stages[Index] {
			return Err(format!(
				"stage descriptors: row {Index} is {} but stage order is {}",
				Descriptor.Stage.ID(),
				All_Stages[Index].ID()
			));
		}

		if Descriptor.ID.is_empty()
			|| Descriptor.Label.is_empty()
			|| Descriptor.Owner.is_empty()
			|| Descriptor.Command.is_empty()
			|| Descriptor.Green.is_empty()
			|| Descriptor.Red.is_empty()
		{
			return Err(format!(
				"stage descriptors: {} has an empty field",
				Descriptor.ID
			));
		}

		if Descriptor.ID != Descriptor.Stage.ID() {
			return Err(format!(
				"stage descriptors: {} row id differs from its stage id {}",
				Descriptor.ID,
				Descriptor.Stage.ID()
			));
		}

		for (Field, Value) in [
			("ID", Descriptor.ID),
			("Label", Descriptor.Label),
			("Owner", Descriptor.Owner),
		] {
			if Descriptors.iter().skip(Index + 1).any(|Each| {
				match Field {
					"ID" => Each.ID == Value,
					"Label" => Each.Label == Value,
					_ => Each.Owner == Value,
				}
			}) {
				return Err(format!(
					"stage descriptors: duplicate {Field} {Value}"
				));
			}
		}

		for (Label, List) in [
			("Inputs", Descriptor.Inputs),
			("Outputs", Descriptor.Outputs),
			("Owner_Inputs", Descriptor.Owner_Inputs),
		] {
			for (At, Selector) in List.iter().enumerate() {
				if Selector.is_empty() {
					return Err(format!(
						"stage descriptors: {} {Label} selector {At} is empty",
						Descriptor.ID
					));
				}

				if List.iter().skip(At + 1).any(|Each| Each == Selector) {
					return Err(format!(
						"stage descriptors: {} repeats {Label} selector {Selector}",
						Descriptor.ID
					));
				}
			}
		}

		for Dependency in Descriptor.Dependencies {
			if !All_Stages.contains(Dependency) {
				return Err(format!(
					"stage descriptors: {} depends on undeclared stage {}",
					Descriptor.ID,
					Dependency.ID()
				));
			}

			if Dependency == &Descriptor.Stage {
				return Err(format!(
					"stage descriptors: {} depends on itself",
					Descriptor.ID
				));
			}
		}
	}

	let mut Done: Vec<Stage> = Vec::new();

	for Stage in All_Stages {
		let mut Visiting: Vec<Stage> = Vec::new();

		Visit_Stage(*Stage, &mut Visiting, &mut Done)?;
	}

	for Container in Stage::Containers() {
		Container.Validate().map_err(|Cause| {
			format!("stage container {}: {Cause}", Container.Id())
		})?;
	}

	Ok(())
}

use crate::Build::Pipeline::{
	Graph::Visit_Stage::Fn as Visit_Stage,
	Stage::{
		All_Stages::Const as All_Stages,
		Enum as Stage,
	},
	StageDescriptor::Descriptors::Const as Stage_Descriptors,
};

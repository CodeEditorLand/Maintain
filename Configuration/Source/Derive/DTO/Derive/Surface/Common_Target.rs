//! # Derive::DTO::Derive::Surface::Common_Target: Resolve one Mapped `Common` target (`Family::DTO::Path`).
//!
//! ## Contract
//!
//! - `Fn`: Resolve one Mapped `Common` target (`Family::DTO::Path`).
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Derive::Surface`; the parent module owns the shared contract.

use crate::Derive::DTO::Manifest::Family::Struct as Family;

use crate::Derive::DTO::Model::Item_Model::Struct as Item_Model;

use crate::Derive::DTO::Model::Project::Struct as Project;

/// Resolve one Mapped `Common` target (`Family::DTO::Path`).
///
/// # Errors
///
/// Returns a message when the target is malformed or names no declared item.
pub fn Fn<'Each>(
	Project:&'Each Project,

	Common:&str,
) -> Result<&'Each Item_Model, String> {
	let Parts:Vec<&str> = Common.split("::").collect();

	if Parts.len() < 3 || Parts[1] != "DTO" {
		return Err(format!(
			"Common target `{Common}` must be `Family::DTO::Path`"
		));
	}

	let Family = Parts[0];

	let Key = Parts[2..].join("::");

	let Model =
		Project.Families.iter().find(|Each| Each.Name == Family).ok_or_else(
			|| format!("Common target family `{Family}` is absent"),
		)?;

	Model.Items.iter().find(|Each| Each.Key == Key).ok_or_else(|| {
		format!("Common target `{Common}` names no declared item")
	})
}

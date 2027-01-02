//! # Build::Resolution::Route::Overlay::All_Overlays: map every overlay onto its Route/Variant row (none discarded, including the `Production.<Base>` sibling files)

/// Map every overlay onto its Route/Variant row (none discarded, including the
/// `Production.<Base>` sibling files).
///
/// # Errors
///
/// Returns `Enum::Refused` when the Route record cannot be parsed.
pub fn Fn(LandRoot: &Path) -> ErrorResultType<Vec<Overlay_Row>> {
	let Tables = Tables(LandRoot)?;

	let mut Names: Vec<String> =
		Tables.Overlays.iter().map(|Each| Each.Name.clone()).collect();

	for Entry in &Tables.Overlays {
		let Sibling = format!("Production.{}", Entry.Name);

		if !Names.contains(&Sibling) && Entry.Name != "Production" {
			Names.push(Sibling);
		}
	}

	Names.sort();

	let mut Out: Vec<Overlay_Row> = Vec::new();

	for Name in Names {
		let (Preset, Row) =
			Resolve_Overlay(&Tables, &Name).ok_or_else(|| {
				RuntimeErrorEnum::Refused(format!(
					"{RECORD}: overlay {Name} does not resolve"
				))
			})?;

		Out.push(Overlay_Row { Overlay: Name, Preset, Row });
	}

	Ok(Out)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Build::Resolution::Route::{
	Overlay::Resolve_Overlay::Fn as Resolve_Overlay,
	Parse::{RECORD::Const as RECORD, Tables::Fn as Tables},
	Table::{
		Overlay::TableOverlayRow as Overlay,
		Overlay_Row::TableOverlay_Row as Overlay_Row,
		Preset::TablePreset as Preset,
		Tables::TableTables as Tables,
	},
};
use self::Fn as All_Overlays;

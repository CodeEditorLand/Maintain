//! # Build::Resolution::Route::Overlay::Resolve_Overlay: Resolve one overlay entry from the record, or its `Production.<Base>`

/// Resolve one overlay entry from the record, or its `Production.<Base>`
/// sibling.
pub(crate) fn Fn(
	Tables:&Tables,

	Overlay:&str,
) -> Option<(Option<String>, Option<Route_Row>)> {

	let Lookup =
		|Name:&str| Tables.Overlays.iter().find(|Each| Each.Name == Name);

	let Entry = match Lookup(Overlay) {
		Some(Each) => Each,

		None => {
			match Overlay.strip_prefix("Production.") {
				Some(Base) => Lookup(Base)?,

				None => return None,
			}
		},
	};

	match &Entry.Preset {
		Some(Name) => {
			let Preset =
				Tables.Presets.iter().find(|Each| Each.Name == *Name)?;

			Some((
				Some(Name.clone()),

				Some(Row_Of(&format!("overlay-{Overlay}"), Preset)),
			))
		},

		None => Some((None, None)),
	}
}

use crate::Build::Resolution::Route::{
	Parse::{
		Tables::Fn as Tables,
	},
	Profile::{
		Row_Of::Fn as Row_Of,
	},
	Table::{
		Overlay::TableOverlayRow as Overlay,
		Preset::TablePreset as Preset,
		Route_Row::TableRoute_Row as Route_Row,
		Tables::TableTables as Tables,
	},
};

use self::Fn as Resolve_Overlay;

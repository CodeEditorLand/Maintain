//! # Build::Resolution::Route::Overlay::For_Overlay: Map one overlay name onto its Route/Variant row (tier-only overlays keep

/// Map one overlay name onto its Route/Variant row (tier-only overlays keep
/// `Preset: None`). A `Production.<Base>` sibling resolves through its base
/// overlay, so every existing `.env.Land.*` file is mapped.
///
/// # Errors
///
/// Returns `Enum::Refused` when the Route record cannot be parsed.
pub fn Fn(LandRoot:&Path, Overlay:&str) -> ErrorResultType<Option<Overlay_Row>> {

	let Tables = Tables(LandRoot)?;

	match Resolve_Overlay(&Tables, Overlay) {
		Some((Preset, Row)) => {
			Ok(Some(Overlay_Row { Overlay:Overlay.to_string(), Preset, Row }))
		},

		None => Ok(None),
	}
}

use std::{
	path::Path,
};

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

use crate::Build::Resolution::Route::{
	Overlay::{
		Resolve_Overlay::Fn as Resolve_Overlay,
	},
	Parse::{
		Tables::Fn as Tables,
	},
	Table::{
		Overlay::TableOverlayRow as Overlay,
		Overlay_Row::TableOverlay_Row as Overlay_Row,
		Preset::TablePreset as Preset,
		Tables::TableTables as Tables,
	},
};

use self::Fn as For_Overlay;

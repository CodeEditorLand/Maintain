//! # DeriveTransport::Transport::Extract::Entry::CommonRoute: Read the Common Domain Route rows.
//!
//! ## Contract
//!
//! - `Fn() -> Type<Vec<RouteRow>>`: one row per Common `Domain::Route` preset
//!   (`Preset/<Name>`), profile (`Profile/<Profile>`) and overlay
//!   (`Overlay/<Overlay>`), carrying the implied transport and route preset.
//! - Refuses a profile or overlay that names an unknown preset as
//!   `Enum::Manifest`.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Extract::Entry`; the parent
//!   module owns the shared contract.
//! - Reads the authored Common Domain Route tables directly; no generated text
//!   table is parsed.

/// Read the Common Domain Route rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a profile or overlay names an unknown preset.
pub fn Fn() -> ErrorResultType<Vec<RouteRow>> {
	let mut Out: Vec<RouteRow> = Vec::new();

	for &(Name, _Shell, _Workbench, _ExtensionHost, Transport, _Compile) in
		Common::Domain::Route::Presets::Const.iter()
	{
		Out.push(RouteRow {
			ID: format!("Preset/{Name}"),

			Kind: String::from("Preset"),

			Transport: Transport.to_string(),

			Route: Name.to_string(),
		});
	}

	for &(Profile, Preset) in Common::Domain::Route::Profiles::Const.iter() {
		Out.push(RouteRow {
			ID: format!("Profile/{Profile}"),

			Kind: String::from("Profile"),

			Transport: Preset_Transport(Preset)?.to_string(),

			Route: Preset.to_string(),
		});
	}

	for Overlay in Common::Domain::Route::Overlays::Const.iter() {
		let (Route, Transport) = match Overlay.Preset {
			Some(Name) => {
				(Name.to_string(), Preset_Transport(Name)?.to_string())
			},

			None => (String::from("Unchanged"), String::new()),
		};

		Out.push(RouteRow {
			ID: format!("Overlay/{}", Overlay.Name),

			Kind: String::from("Overlay"),

			Transport,

			Route,
		});
	}

	Ok(Out)
}

fn Preset_Transport(Preset: &str) -> ErrorResultType<&'static str> {
	Common::Domain::Route::Presets::Const
		.iter()
		.find(|Row| Row.0 == Preset)
		.map(|Row| Row.4)
		.ok_or_else(|| {
			RuntimeErrorEnum::Manifest(format!(
				"transport: Common Domain Route row references unknown preset `{Preset}`"
			))
		})
}

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Transport::Extract::Record::RouteRow::RecordRouteRow as RouteRow;

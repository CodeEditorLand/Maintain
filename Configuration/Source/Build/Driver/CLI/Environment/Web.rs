//! # Build::Driver::CLI::Environment::Web: Whether a profile builds the node server product instead of the Tauri app.

/// Whether a profile builds the node server product instead of the Tauri app.
///
/// The `web-browser` profile is the browser deployment without Tauri
/// dependencies; a profile that declares the same shape under another name
/// (workbench `Browser` with `tauri_ipc` and `mountain_providers` off) is
/// the same product.
pub(crate) fn Fn(Name:&str, Entry:&Profile) -> bool {

	if Name == "web-browser" {
		return true;
	}

	(Entry.Workbench.as_deref() == Some("Browser"))

		&& Entry.Features.as_ref().is_some_and(|Each| {
			M!(Each |> Key("tauri_ipc")) == Some(&false)

				&& M!(Each |> Key("mountain_providers")) == Some(&false)
		})
}

use crate::{
	Build::Driver::CLI::{
		Resolve::{
			Build::Fn as Build,
		},
	},
	Configuration::Profile::ConfigurationProfileRow as Profile,
};

use self::Fn as Web;

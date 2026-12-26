//! # Build::Resolution::Host::Server_Entry: The bundled `serve.js` resource path the server launcher probes

/// The bundled `serve.js` resource path the server launcher probes
/// (`Server/Target/Microsoft/VSCode/serve.js`), taken from the `Tauri-Server`
/// host entries.
pub fn Fn() -> String {

	Store::Interface::Host::Declaration::Entry::Defaults()
		.into_iter()
		.find(|Each| {
			Each.Host == "Tauri-Server" && Each.To.ends_with("/serve.js")
		})
		.map(|Each| Each.To)
		.unwrap_or_default()
}

use bbtree::unsync::BBTreeMap;

use crate::{
	Build::Resolution::Host::{
		Needed::Fn as Needed,
		Resolution::Struct as Resolution,
		Resolve::Fn as Resolve,
		Resource_Key::Fn as Resource_Key,
		Workbench_Route::Fn as Workbench_Route,
	},
	Runtime::Error::{Enum, Result::Type},
};

use self::Fn as Server_Entry;

//! # Build::Resolution::Host::Server_Entry: The bundled `serve.js` resource path the server launcher probes

/// The bundled `serve.js` resource path the server launcher probes
/// (`Server/Target/Microsoft/VSCode/serve.js`), taken from the `Tauri-Server`
/// host entries.
pub fn Fn() -> String {
	Rest::Bundle::ResourceTable::Collect::From_Host("Tauri-Server")
		.Rows
		.into_iter()
		.find(|Row| Row.Destination.ends_with("/serve.js"))
		.map(|Row| Row.Destination)
		.unwrap_or_default()
}

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::Resolution::Host::{
		Needed::Fn as Needed,
		Resolution::Struct as Resolution,
		Resolve::Fn as Resolve,
		Resource_Key::Fn as Resource_Key,
		Workbench_Route::Fn as Workbench_Route,
	},
};
use self::Fn as Server_Entry;

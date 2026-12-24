//! # Build::Resolution::Host::Server_Entry: The bundled `serve.js` resource path the server launcher probes

use bbtree::unsync::BBTreeMap;
use crate::Runtime::Error::{Enum, Result::Type};

use self::Fn as Server_Entry;
use crate::Build::Resolution::Host::Resolution::Struct as Resolution;
use crate::Build::Resolution::Host::Resource_Key::Fn as Resource_Key;
use crate::Build::Resolution::Host::Workbench_Route::Fn as Workbench_Route;
use crate::Build::Resolution::Host::Resolve::Fn as Resolve;
use crate::Build::Resolution::Host::Needed::Fn as Needed;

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

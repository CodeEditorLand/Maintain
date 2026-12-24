//! # Build::Resolution::Host::Resolution: One resolved host: which adapter, what `frontendDist`, which resources.

use bbtree::unsync::BBTreeMap;
use crate::Runtime::Error::{Enum, Result::Type};

use self::Struct as Resolution;
use crate::Build::Resolution::Host::Resource_Key::Fn as Resource_Key;
use crate::Build::Resolution::Host::Workbench_Route::Fn as Workbench_Route;
use crate::Build::Resolution::Host::Resolve::Fn as Resolve;
use crate::Build::Resolution::Host::Server_Entry::Fn as Server_Entry;
use crate::Build::Resolution::Host::Needed::Fn as Needed;

/// One resolved host: which adapter, what `frontendDist`, which resources.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The host adapter id (`Tauri`, `Tauri-Embed`, `Tauri-Server`).
	pub Host:String,

	/// The `build.frontendDist` value (a directory for the embedded asset map
	/// - `Tauri` and `Tauri-Embed` - a URL for the server tier so nothing is
	/// embedded).
	pub FrontendDist:String,

	/// `(key relative to Element/Mountain, destination)` pairs, in row order.
	pub Resources:Vec<(String, String)>,
}

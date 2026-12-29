//! # Build::Resolution::Host::Resolution: One resolved host: which adapter, what `frontendDist`, which resources.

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

	/// Whether the host embeds `Target/frontend`, from the typed
	/// `KnowledgeDCE` host derivation (`Decide::ResolveHostOf`): true for
	/// `Tauri` and `Tauri-Embed` (both resolve `frontendDist` to the local
	/// tree), false only for the URL-loading `Tauri-Server`.
	pub EmbeddedAssets:bool,
}

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::Resolution::Host::{
		Needed::Fn as Needed,
		Resolve::Fn as Resolve,
		Resource_Key::Fn as Resource_Key,
		Server_Entry::Fn as Server_Entry,
		Workbench_Route::Fn as Workbench_Route,
	},
};
use self::Struct as Resolution;

//! # Build::Resolution::Host::Resolution: One resolved host: which adapter, what `frontendDist`, which resources.

/// One resolved host: which adapter, what `frontendDist`, which resources.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostResolution {
	/// The host adapter id (`Tauri`, `Tauri-Embed`, `Tauri-Server`).
	pub Host: String,

	/// The `build.frontendDist` value (a directory for the embedded asset map
	/// - `Tauri` and `Tauri-Embed` - a URL for the server tier so nothing is
	/// embedded).
	pub FrontendDist: String,

	/// `(key relative to Element/Mountain, destination)` pairs, in row order.
	pub Resources: Vec<(String, String)>,

	/// Whether the host embeds `Target/frontend`, from the typed
	/// `KnowledgeDCE` host derivation (`Decide::ResolveHostOf`): true for
	/// `Tauri` and `Tauri-Embed` (both resolve `frontendDist` to the local
	/// tree), false only for the URL-loading `Tauri-Server`.
	pub EmbeddedAssets: bool,
}

use self::HostResolution as Resolution;

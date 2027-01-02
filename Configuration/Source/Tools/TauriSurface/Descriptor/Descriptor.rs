//! # Tools::TauriSurface::Descriptor::Descriptor: the parsed `TauriSecurity.json` descriptor.
//!
//! ## Contract
//!
//! - `Struct`: The parsed `TauriSecurity.json` descriptor.
//! - `Type`: the canonical `DescriptorKind` Container row; `As_Container` wraps
//!   the body.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// The parsed `TauriSecurity.json` descriptor.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Capability name -> policy.
	#[serde(default, rename = "capabilities")]
	pub Capabilities: BBTreeMap<String, CapabilityPolicy>,

	/// Files whose `generate_handler![...]` blocks register app commands.
	#[serde(default, rename = "commandSources")]
	pub Command_Sources: Vec<String>,

	/// Authored webview source roots scanned for plugin usage.
	#[serde(default, rename = "webviewSources")]
	pub Webview_Sources: Vec<String>,

	/// The static MIME table source path override.
	#[serde(default, rename = "mimeTable")]
	pub MIME_Table: Option<String>,
}

// Canonical ConfigurationDescriptor Container kind (`Body = Struct`).
Common::Define_Notice_Kind!(
	DescriptorKind,
	"ConfigurationDescriptor",
	Struct,
	Columns =
		["Capabilities", "Command_Sources", "Webview_Sources", "MIME_Table"]
);

/// Canonical Container row for one Descriptor.
pub type Type = Common::Notice::Row<DescriptorKind>;

impl Struct {
	/// Wraps this Descriptor row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(String::from("ConfigurationDescriptor"), self.clone())
	}
}

use bbtree::unsync::BBTreeMap;

use crate::Tools::TauriSurface::Descriptor::CapabilityPolicy::Struct as CapabilityPolicy;

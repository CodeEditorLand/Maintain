//! # Dependency::Upstream: the pinned upstream runtime and toolchain versions
//!
//! ## Contract
//!
//! - `Struct`: the pinned VS Code revision and version, Tauri version, Electron
//!   version and MSBuild ID, Node.js version and Rust toolchain channel.
//! - `VSCodeRevision` MUST be the full 40-character lowercase commit of the
//!   Editor checkout the tree consumes.
//! - `MUST` keep the values as authored in `Manifest::Static()`; projections
//!   read the targets and `Drift` reports differences.
//!
//! ## Limits
//!
//! - Does not resolve the gitlink chain itself; `Project::Gitlink_Table` does.
//! - Does not pin the pnpm version; `Package_Manager::Struct` owns it.

/// The pinned upstream runtime and toolchain versions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DependencyUpstream {
	/// Full lowercase commit of the upstream VS Code Editor checkout.
	pub VSCodeRevision: &'static str,

	/// The upstream VS Code product version.
	pub VSCodeVersion: &'static str,

	/// The Tauri core and CLI version.
	pub TauriVersion: &'static str,

	/// The Electron version the upstream Editor declares.
	pub ElectronVersion: &'static str,

	/// The Electron MSBuild ID the upstream Editor declares.
	pub ElectronMSBuildID: &'static str,

	/// The Node.js version the Land workspace pins.
	pub NodeVersion: &'static str,

	/// The Rust toolchain channel `rust-toolchain.toml` requests.
	pub RustToolchain: &'static str,
}

/// Validates one DependencyUpstream row: VSCodeRevision is required.
pub fn Validate_DependencyUpstream(
	Body: &DependencyUpstream,
) -> Result<(), String> {
	if Body.VSCodeRevision.trim().is_empty() {
		return Err(String::from(
			"DependencyDependencyUpstream: VSCodeRevision is required",
		));
	}

	Ok(())
}

/// Canonical DependencyDependencyUpstream Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	DependencyUpstreamKind,
	"DependencyDependencyUpstream",
	DependencyUpstream,
	Columns = [
		"VSCodeRevision",
		"VSCodeVersion",
		"TauriVersion",
		"ElectronVersion",
		"ElectronMSBuildID",
		"NodeVersion",
		"RustToolchain"
	],
	Validate = Validate_DependencyUpstream
);
/// Canonical Container row for one DependencyUpstream.
pub type DependencyUpstreamContainer = Carrier::Row<DependencyUpstreamKind>;

impl DependencyUpstream {
	/// Wraps this DependencyUpstream row as one canonical Container row.
	pub fn As_Container(&self) -> DependencyUpstreamContainer {
		DependencyUpstreamContainer::From_Body(
			format!("DependencyDependencyUpstream:{}", self.VSCodeRevision),
			self.clone(),
		)
	}
}

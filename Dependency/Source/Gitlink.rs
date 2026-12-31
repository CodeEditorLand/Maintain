//! # Dependency::Gitlink: the repository gitlinks the root pins
//!
//! ## Contract
//!
//! - `Struct`: one root submodule pin: `Path`, full lowercase `Revision`,
//!   `.gitmodules` `URL` and `Branch`.
//! - `ROWS`: every root submodule declared by `.gitmodules`.
//! - `MUST` keep the URL and branch verbatim from `.gitmodules`.
//!
//! ## Limits
//!
//! - Pins the recorded gitlink (what the root index stores), not the
//!   checked-out submodule HEAD; `Project::Gitlink_Table` reads both and
//!   `Drift` reports a checkout that differs from the recorded pin.
//! - Nested upstream gitlinks (`Dependency/Microsoft/...`) are resolved by the
//!   projection to produce `Upstream::VSCodeRevision`; they are not rows here.

/// One root submodule gitlink pin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DependencyGitlink {
	/// The submodule path relative to the Land root.
	pub Path: &'static str,

	/// The full lowercase commit the root gitlink records.
	pub Revision: &'static str,

	/// The submodule URL from `.gitmodules`.
	pub URL: &'static str,

	/// The submodule branch from `.gitmodules`.
	pub Branch: &'static str,
}

/// The root gitlinks.
pub const ROWS: &[DependencyGitlink] = &[
	DependencyGitlink {
		Path: "Dependency",

		Revision: "194f942c052e57b685ea760ece500227b91adf8f",

		URL: "ssh://git@github.com/DependencyCodeEditorLand/Dependency.git",

		Branch: "Current",
	},
	DependencyGitlink {
		Path: "Element",

		Revision: "caff5ada6f5e140f3e2aed9e6b5c5160036d9025",

		URL: "ssh://git@github.com/CodeEditorLand/Element.git",

		Branch: "Current",
	},
	DependencyGitlink {
		Path: "Documentation/Rust",

		Revision: "65a19bff255ddbf67a989b17d162c5a15e0df197",

		URL: "ssh://git@github.com/DocumentationCodeEditorLand/RustDocumentationLand.git",

		Branch: "Current",
	},
];

/// Validates one DependencyGitlink row: Path is required.
pub fn Validate_DependencyGitlink(
	Body: &DependencyGitlink,
) -> Result<(), String> {
	if Body.Path.trim().is_empty() {
		return Err(String::from(
			"DependencyDependencyGitlink: Path is required",
		));
	}

	Ok(())
}

/// Canonical DependencyDependencyGitlink Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	DependencyGitlinkKind,
	"DependencyDependencyGitlink",
	DependencyGitlink,
	Columns = ["Path", "Revision", "URL", "Branch"],
	Validate = Validate_DependencyGitlink
);
/// Canonical Container row for one DependencyGitlink.
pub type DependencyGitlinkContainer = Carrier::Row<DependencyGitlinkKind>;

impl DependencyGitlink {
	/// Wraps this DependencyGitlink row as one canonical Container row.
	pub fn As_Container(&self) -> DependencyGitlinkContainer {
		DependencyGitlinkContainer::From_Body(
			format!("DependencyDependencyGitlink:{}", self.Path),
			self.clone(),
		)
	}
}

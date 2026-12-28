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
pub struct Struct {
	/// The submodule path relative to the Land root.
	pub Path:&'static str,

	/// The full lowercase commit the root gitlink records.
	pub Revision:&'static str,

	/// The submodule URL from `.gitmodules`.
	pub URL:&'static str,

	/// The submodule branch from `.gitmodules`.
	pub Branch:&'static str,
}

/// The root gitlinks.
pub const ROWS:&[Struct] = &[
	Struct {
		Path:"Dependency",

		Revision:"78eef0b495eb960e0e07734350ea0848001f8bbf",

		URL:"ssh://git@github.com/DependencyCodeEditorLand/Dependency.git",

		Branch:"Current",
	},

	Struct {
		Path:"Element",

		Revision:"caff5ada6f5e140f3e2aed9e6b5c5160036d9025",

		URL:"ssh://git@github.com/CodeEditorLand/Element.git",

		Branch:"Current",
	},

	Struct {
		Path:"Documentation/Rust",

		Revision:"98b2bf37779c3c6905b8ba16ceb565af656608fb",

		URL:"ssh://git@github.com/DocumentationCodeEditorLand/RustDocumentationLand.git",

		Branch:"Current",
	},
];

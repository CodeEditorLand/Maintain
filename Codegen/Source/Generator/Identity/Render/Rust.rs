//! # Codegen::Generator::Identity::Render::Rust: render the typed identity as Rust constants
//!
//! ## Contract
//!
//! - `Fn(Identity:&Struct) -> String`: render the resolved product identity as
//!   `pub const` string constants mirroring the TypeScript module names
//!   (`ProductNameShort`, `ProductURLProtocol`, ...). Optional fields are
//!   emitted only when the product document carries them, matching the
//!   TypeScript renderer.
//! - Deterministic: the same identity yields identical text; no timestamps.
//!
//! ## Limits
//!
//! - Does not write the module; `Fn::Fn` owns the write decision through
//!   `Codegen::Engine::Emit::Write`, which stamps the provenance banner.

/// Render the resolved identity as Rust constants.
pub fn Fn(Identity:&Struct) -> String {
	let mut Out = String::from(
		"//! # ProductIdentity: generated product identity constants\n//!\n//! Projected from `Element/Sky/Public/product.json` by `Maintain Codegen Identity`;\n//! consume through `Common::Generated::ProductIdentity`. Do not edit by hand.\n\n",
	);

	fn Constant(Out:&mut String, Name:&str, Value:&str) {
		let _ = write!(
			Out,
			"/// {Name} projected from Element/Sky/Public/product.json.\n"
		);

		let _ = write!(Out, "pub const {Name}:&str = {:?};\n\n", Value);
	}

	Constant(&mut Out, "ProductNameShort", &Identity.NameShort);

	Constant(&mut Out, "ProductNameLong", &Identity.NameLong);

	Constant(&mut Out, "ProductApplicationName", &Identity.ApplicationName);

	Constant(&mut Out, "ProductDataFolderName", &Identity.DataFolderName);

	Constant(&mut Out, "ProductVersion", &Identity.Version);

	Constant(&mut Out, "ProductCommit", &Identity.Commit);

	if let Some(Quality) = &Identity.Quality {
		Constant(&mut Out, "ProductQuality", Quality);
	}

	Constant(&mut Out, "ProductURLProtocol", &Identity.URLProtocol);

	Constant(
		&mut Out,
		"ProductServerApplicationName",
		&Identity.ServerApplicationName,
	);

	if let Some(Embedder) = &Identity.EmbedderIdentifier {
		Constant(&mut Out, "ProductEmbedderIdentifier", Embedder);
	}

	if let Some(Bundle) = &Identity.DarwinBundleIdentifier {
		Constant(&mut Out, "ProductDarwinBundleIdentifier", Bundle);
	}

	if let Some(License) = &Identity.LicenseURL {
		Constant(&mut Out, "ProductLicenseURL", License);
	}

	if let Some(Report) = &Identity.ReportIssueURL {
		Constant(&mut Out, "ProductReportIssueURL", Report);
	}

	if let Some(Server) = &Identity.ServerDataFolderName {
		Constant(&mut Out, "ProductServerDataFolderName", Server);
	}

	if Out.ends_with("\n\n") {
		Out.pop();
	}

	Out
}

use std::fmt::Write as _;

use super::super::Typed::Struct;

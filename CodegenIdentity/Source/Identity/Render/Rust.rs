//! # CodegenIdentity::Identity::Render::Rust: render the typed identity as Rust constants
//!
//! ## Contract
//!
//! - `Fn(Identity:&Struct) -> String`: render the resolved product identity as
//!   `pub const` string constants mirroring the TypeScript module names
//!   (`ProductNameShort`, `ProductURLProtocol`, ...). Optional fields are
//!   emitted only when the product document carries them, matching the
//!   TypeScript renderer. The `extensionsGallery` object is projected as the
//!   four typed `ProductExtensionsGallery*` constants (`ServiceURL`, `ItemURL`,
//!   `ResourceURLTemplate` and the `TrustedSignerSHA256` pin slice), so
//!   Common's `Probe::Gallery` reads one generated projection instead of
//!   embedding the Sky product asset.
//! - Deterministic: the same identity yields identical text; no timestamps.
//!
//! ## Limits
//!
//! - Does not write the module; `Fn::Fn` owns the write decision through
//!   `Generator::CodegenEngine::Engine::Emit::Write`, which stamps the provenance banner.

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

	let Gallery = Identity.ExtensionsGallery.as_ref();

	fn Gallery_Text<'a>(
		Gallery:Option<&'a serde_json::Value>,
		Name:&str,
	) -> &'a str {
		Gallery
			.and_then(|Value| Value.as_object())
			.and_then(|Object| Object.get(Name))
			.and_then(|Value| Value.as_str())
			.unwrap_or("")
	}

	Constant(
		&mut Out,
		"ProductExtensionsGalleryServiceURL",
		Gallery_Text(Gallery, "serviceUrl"),
	);

	Constant(
		&mut Out,
		"ProductExtensionsGalleryItemURL",
		Gallery_Text(Gallery, "itemUrl"),
	);

	Constant(
		&mut Out,
		"ProductExtensionsGalleryResourceURLTemplate",
		Gallery_Text(Gallery, "resourceUrlTemplate"),
	);

	let Pins:Vec<&str> = match Gallery
		.and_then(|Value| Value.as_object())
		.and_then(|Object| Object.get("trustedSignerSHA256"))
	{
		Some(serde_json::Value::String(Text)) => vec![Text.as_str()],

		Some(serde_json::Value::Array(Items)) => {
			Items.iter().filter_map(serde_json::Value::as_str).collect()
		},

		_ => Vec::new(),
	};

	let _ = write!(
		Out,
		"/// ProductExtensionsGalleryTrustedSignerSHA256 projected from Element/Sky/Public/product.json.\n"
	);

	if Pins.is_empty() {
		Out.push_str(
			"pub const ProductExtensionsGalleryTrustedSignerSHA256:&[&str] = &[];\n\n",
		);
	} else {
		Out.push_str(
			"pub const ProductExtensionsGalleryTrustedSignerSHA256:&[&str] = &[\n",
		);

		for Pin in &Pins {
			let _ = writeln!(Out, "\t{:?},", Pin);
		}

		Out.push_str("];\n\n");
	}

	if Out.ends_with("\n\n") {
		Out.pop();
	}

	Out
}

use std::fmt::Write as _;

use super::super::Typed::Struct;

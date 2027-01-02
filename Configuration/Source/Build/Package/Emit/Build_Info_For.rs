//! # Build::Package::Emit::Build_Info_For: derive the typed build info for one package
//!
//! ## Contract
//!
//! - `Fn(Land_Root, Source, Plan, Created_At)`: the typed build version projection
//!   from the product document and the package source; returns `None` when the
//!   product document cannot be read.
//!
//! ## Limits
//!
//! - Projection only; product and plan parsing stay with their owners.

/// Derive the typed build info from the product document, the package source
/// and the canonical plan. Returns `None` when the product document cannot be
/// read, leaving the manifest field absent rather than guessing a version.
pub fn Fn(
	Land_Root: &Path,

	Source: &Package_Source,

	Plan: &crate::Build::Resolution::Plan::ResolutionPlanRow::Struct,

	Created_At: &str,
) -> Option<Identity::BuildInfo::Model::Struct> {
	let Document = ::CodegenProduct::Product::Read::Fn(Land_Root).ok()?;

	let Text = |Key: &str| -> Option<String> {
		Document
			.Data
			.get(Key)
			.and_then(serde_json::Value::as_str)
			.map(str::to_string)
	};

	let Commit = if Source.Commit.trim().is_empty() {
		Text("commit").unwrap_or_else(|| String::from("dev"))
	} else {
		Source.Commit.clone()
	};

	let Input = Identity::BuildInfo::Input::BuildInfoInputRow {
		Product: Text("nameShort")?,

		Version: Text("version")?,

		Channel: Text("quality").unwrap_or_else(|| String::from("development")),

		Commit,

		Build_Date: Some(Created_At.to_string()),

		Build_Kind: Some(Source.Build_Kind.clone()),

		Platform: None,

		Features: Plan.Features.clone(),
	};

	Identity::BuildInfo::Collect::Fn(&Input).ok()
}

use std::path::Path;

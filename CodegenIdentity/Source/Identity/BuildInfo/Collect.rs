//! # CodegenIdentity::Identity::BuildInfo::Collect: resolve the typed build info from the product identity and environment

/// Resolve the typed build info from the product identity and the resolved
/// build environment.
///
/// # Errors
///
/// Returns `Enum::Refused` when the `.env.Land*` environment cannot be
/// resolved and `Enum::Manifest` when a required build info field is empty.
pub fn Fn(
	LandRoot: &Path,

	Identity: &super::super::Typed::IdentityTyped,
) -> ErrorResultType<::Identity::BuildInfo::Model::Struct> {
	let Values = ::CodegenProduct::Product::Environment::Fn::Fn(LandRoot)?;

	let Pick = |Key: &str| -> Option<String> {
		Values.get(Key).cloned().filter(|Each| !Each.trim().is_empty())
	};

	let Build_Date =
		Pick("LandBuildDate").or_else(|| Pick("BuildDate")).or_else(|| {
			Pick("SOURCE_DATE_EPOCH")
				.and_then(|Each| Each.parse::<i64>().ok())
				.and_then(|Seconds| {
					chrono::DateTime::<chrono::Utc>::from_timestamp(Seconds, 0)
				})
				.map(|Each| Each.format("%Y-%m-%dT%H:%M:%SZ").to_string())
		});

	let Build_Kind = Pick("LandBuildKind").or_else(|| Pick("BuildKind"));

	let Platform = Pick("LandBuildPlatform").or_else(|| Pick("BuildPlatform"));

	let Features: Vec<String> = Pick("LandBuildFeatures")
		.map(|Each| {
			Each.split([',', ' '])
				.map(str::trim)
				.filter(|Each| !Each.is_empty())
				.map(str::to_string)
				.collect()
		})
		.unwrap_or_default();

	::Identity::BuildInfo::Collect::Fn(
		&::Identity::BuildInfo::Input::BuildInfoInputRow {
			Product: Identity.NameShort.clone(),

			Version: Identity.Version.clone(),

			Channel: Identity
				.Quality
				.clone()
				.unwrap_or_else(|| String::from("development")),

			Commit: Identity.Commit.clone(),

			Build_Date,

			Build_Kind,

			Platform,

			Features,
		},
	)
	.map_err(RuntimeErrorEnum::Manifest)
}

/// Resolve the typed build info directly from a parsed `product.json`
/// document and the resolved build environment.
///
/// # Errors
///
/// Returns `Enum::Refused` when the environment cannot be resolved,
/// `Enum::Manifest` when the product document is not an object, a required
/// product field is missing, or a required build info field is empty.
pub fn From_Product(
	LandRoot: &Path,

	Data: &serde_json::Value,
) -> ErrorResultType<::Identity::BuildInfo::Model::Struct> {
	let Typed = super::super::Decode::Resolve::Fn(Data)?;

	Fn(LandRoot, &Typed)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

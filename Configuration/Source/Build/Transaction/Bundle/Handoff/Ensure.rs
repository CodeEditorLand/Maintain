//! # Build::Transaction::Bundle::Handoff::Ensure: Ensure the Rest bundle exists, validate its manifest, and hand it to Sky.

/// Ensure the Rest bundle exists, validate its manifest, and hand it to Sky.
///
/// # Errors
///
/// Returns `Enum::Refused` when the decision is not bundled, the compiled Rest
/// tree is absent, Rest exits non-zero, or the manifest fails schema, file,
/// hash or entry validation.
pub fn Fn(
	LandRoot: &Path,

	Plan: &Decision::ContractDecisionRow,

	Environment: &mut BBTreeMap<String, String>,

	Rest: &str,

	Release: bool,
) -> ErrorResultType<Handoff> {
	if Plan.Mode != "bundled" {
		return Err(RuntimeErrorEnum::Refused(format!(
			"Bundle::Ensure requires mode=bundled; profile {} resolved mode={}",
			Plan.Profile, Plan.Mode
		)));
	}

	let Request_Rel =
		format!("Element/Rest/Target/Bundle/request-{}.json", Plan.BuildID);

	let Out_Rel =
		format!("Element/Rest/Target/Bundle/{}/{}", Plan.BuildID, Plan.Variant);

	let Request_Path = LandRoot.join(&Request_Rel);

	let Out_Directory = LandRoot.join(&Out_Rel);

	let Source_Digest = Source_Digest(LandRoot)?;

	let mut Request = Request {
		Base_URL: Plan.Base.clone(),

		Build_ID: Plan.BuildID.clone(),

		Cache_Key: String::new(),

		Defines: Plan.Defines.clone(),

		Entry: Plan.Entry.clone(),

		Externals: Plan.Externals.clone(),

		Mode: Plan.Mode.clone(),

		Out_Directory: String::from("Element/Rest/Target/Bundle"),

		Overlays: Plan.Overlays.clone(),

		Profile: Plan.Profile.clone(),

		Route: Plan.Route.clone(),

		Schema: String::from(REQUEST_SCHEMA),

		Shims: Plan.Shims.clone(),

		Source_Digest,

		Variant: Plan.Variant.clone(),
	};

	Request.Cache_Key = Cache_Key(&Request);

	Hosted::File::Writes::WriteChanged::Fn(
		&Request_Path,
		&(serde_json::to_string_pretty(&Request).map_err(|Cause| {
			RuntimeErrorEnum::Refused(format!(
				"bundle request serialise: {Cause}"
			))
		})? + "\n"),
	)
	.map_err(|Cause| {
		RuntimeErrorEnum::Refused(format!(
			"bundle request {}: {Cause}",
			Request_Path.display()
		))
	})?;

	let _ = Hosted::Scan::Cache::Invalidate_Any(&Request_Path);

	let Program = match Rest.trim().is_empty() {
		true => {
			Constructive::Requirement::Binary::Fn("Rest", LandRoot, Release)
		},

		false => Rest.to_string(),
	};

	let Pairs: Vec<(&str, &str)> = Environment
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	let Args_Owned = Rest::CLI::Parser::Registry::Command::Fn(
		Rest::CLI::Parser::Registry::WorkbenchBundle::Const,
		&[
			(
				Rest::CLI::Parser::Registry::Request::Const.Name,
				Some(Request_Rel.as_str()),
			),
			(Rest::CLI::Parser::Registry::Out::Const.Name, Some(Out_Rel.as_str())),
		],
	)
	.map_err(|Cause| {
		RuntimeErrorEnum::Refused(format!("Rest WorkbenchBundle: {Cause}"))
	})?;

	let Args: Vec<&str> = Args_Owned.iter().map(String::as_str).collect();

	let Manifest_Path = Out_Directory.join("manifest.json");

	// With `LAND_REACTOR_BUILD=1`, the bundle cache skips `Rest
	// WorkbenchBundle` when the request fingerprint and the validated manifest
	// still match, repairs missing or altered outputs from verified
	// content-addressed blobs, and otherwise runs the unchanged stage and
	// records the marker. With the env unset this calls the unchanged stage
	// directly and touches no cache file.
	let Manifest_Digest = crate::Build::Transaction::Bundle::Cache::Run::Fn(
		LandRoot,
		&Request,
		&Out_Directory,
		&Out_Rel,
		Some(Path::new(&Program)),
		&*Environment,
		|| {
			let Code = ::Runtime::Command::Stream::Fn(
				&Program, &Args, LandRoot, &Pairs,
			)
			.map_err(|Cause| {
				RuntimeErrorEnum::Refused(format!(
					"Rest WorkbenchBundle could not run: {Cause}"
				))
			})?;

			if Code != 0 {
				return Err(RuntimeErrorEnum::Refused(format!(
					"Rest WorkbenchBundle exited {Code} for buildID {}",
					Plan.BuildID
				)));
			}

			Validate_Manifest(&Out_Directory, &Manifest_Path, Plan)
		},
		|| Validate_Manifest(&Out_Directory, &Manifest_Path, Plan),
	)?;

	let Manifest_Text = Manifest_Path.to_string_lossy().into_owned();

	let Dir_Text = Out_Directory.to_string_lossy().into_owned();

	let Request_Text = Request_Path.to_string_lossy().into_owned();

	Environment
		.insert(String::from("LAND_REST_BUNDLE_MANIFEST"), Manifest_Text);

	Environment.insert(String::from("LAND_REST_BUNDLE_DIR"), Dir_Text);

	Environment
		.insert(String::from("LAND_REST_BUNDLE_VARIANT"), Plan.Variant.clone());

	Environment
		.insert(String::from("LAND_REST_BUNDLE_BASE"), Plan.Base.clone());

	Environment.insert(
		String::from("LAND_REST_BUNDLE_BUILD_ID"),
		Plan.BuildID.clone(),
	);

	Environment.insert(String::from("LAND_REST_BUNDLE_REQUEST"), Request_Text);

	Environment
		.insert(String::from("LAND_REST_BUNDLE_MODE"), Plan.Mode.clone());

	Environment
		.insert(String::from("LandBundleCacheKey"), Request.Cache_Key.clone());

	Environment.insert(
		String::from("LandBundleManifestDigest"),
		Manifest_Digest.clone(),
	);

	Ok(Handoff {
		Base: Plan.Base.clone(),

		Build_ID: Plan.BuildID.clone(),

		Cache_Key: Request.Cache_Key,

		Dir: Out_Directory,

		Manifest: Manifest_Path,

		Manifest_Digest,

		Mode: Plan.Mode.clone(),

		Request: Request_Path,

		Variant: Plan.Variant.clone(),
	})
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Build::{
	Contract::Decision,
	Transaction::Bundle::{
		Contract::{
			Handoff::ContractHandoff as Handoff,
			Request::ContractRequestRow as Request,
			RequestSchema::Const as REQUEST_SCHEMA,
		},
		Handoff::{
			Cache_Key::Fn as Cache_Key,
			Source_Digest::Fn as Source_Digest,
			Validate_Manifest::Fn as Validate_Manifest,
		},
	},
};
use self::Fn as Ensure;
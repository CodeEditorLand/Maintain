//! # Build::Transaction::Bundle::Handoff::Ensure: Ensure the Rest bundle exists, validate its manifest, and hand it to Sky.

use std::{
	collections::{BTreeMap, BTreeSet, HashMap},
	path::{Component, Path, PathBuf},
};
use serde::{Deserialize, Serialize};
use crate::{
	Build::Contract::Decision,
	Runtime::Error::{Enum, Result::Type},
};

use self::Fn as Ensure;
use crate::Build::Transaction::Bundle::Contract::RequestSchema::Const as REQUEST_SCHEMA;
use crate::Build::Transaction::Bundle::Contract::ManifestSchema::Const as MANIFEST_SCHEMA;
use crate::Build::Transaction::Bundle::Contract::Request::Struct as Request;
use crate::Build::Transaction::Bundle::Contract::Handoff::Struct as Handoff;
use crate::Build::Transaction::Bundle::Handoff::Source_Digest::Fn as Source_Digest;
use crate::Build::Transaction::Bundle::Handoff::Cache_Key::Fn as Cache_Key;
use crate::Build::Transaction::Bundle::Handoff::Validate_Manifest::Fn as Validate_Manifest;
use crate::Build::Transaction::Bundle::Handoff::Safe_Relative::Fn as Safe_Relative;
use crate::Build::Transaction::Bundle::Handoff::Safe_Url_Path::Fn as Safe_Url_Path;

/// Ensure the Rest bundle exists, validate its manifest, and hand it to Sky.
///
/// # Errors
///
/// Returns `Enum::Refused` when the decision is not bundled, the compiled Rest
/// tree is absent, Rest exits non-zero, or the manifest fails schema, file,
/// hash or entry validation.
pub fn Fn(
	LandRoot:&Path,

	Plan:&Decision::Struct,

	Environment:&mut HashMap<String, String>,

	Rest:&str,

	Release:bool,
) -> Type<Handoff> {
	if Plan.Mode != "bundled" {
		return Err(Enum::Refused(format!(
			"Bundle::Ensure requires mode=bundled; profile {} resolved mode={}",
			Plan.Profile, Plan.Mode
		)));
	}

	let Request_Rel =
		format!("Element/Rest/Target/Bundle/request-{}.json", Plan.BuildId);

	let Out_Rel =
		format!("Element/Rest/Target/Bundle/{}/{}", Plan.BuildId, Plan.Variant);

	let Request_Path = LandRoot.join(&Request_Rel);

	let Out_Dir = LandRoot.join(&Out_Rel);

	let Source_Digest = Source_Digest(LandRoot)?;

	let mut Request = Request {
		Base_Url:Plan.Base.clone(),

		Build_Id:Plan.BuildId.clone(),

		Cache_Key:String::new(),

		Defines:Plan.Defines.clone(),

		Entry:Plan.Entry.clone(),

		Externals:Plan.Externals.clone(),

		Mode:Plan.Mode.clone(),

		Out_Dir:String::from("Element/Rest/Target/Bundle"),

		Overlays:Plan.Overlays.clone(),

		Profile:Plan.Profile.clone(),

		Route:Plan.Route.clone(),

		Schema:String::from(REQUEST_SCHEMA),

		Shims:Plan.Shims.clone(),

		Source_Digest,

		Variant:Plan.Variant.clone(),
	};

	Request.Cache_Key = Cache_Key(&Request);

	let Text = serde_json::to_string_pretty(&Request).map_err(|Cause| {
		Enum::Refused(format!("bundle request serialise: {Cause}"))
	})? + "\n";

	Hosted::File::WriteChanged::Fn(&Request_Path, &Text).map_err(|Cause| {
		Enum::Refused(format!(
			"bundle request {}: {Cause}",
			Request_Path.display()
		))
	})?;

	let Program = match Rest.trim().is_empty() {
		true => Constructive::Requirement::Binary::Fn("Rest", LandRoot, Release),

		false => Rest.to_string(),
	};

	let Pairs:Vec<(&str, &str)> = Environment
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	let Args = [
		"WorkbenchBundle",
		"--Request",
		Request_Rel.as_str(),
		"--Out",
		Out_Rel.as_str(),
	];

	let Code =
		crate::Runtime::Command::Stream::Fn(&Program, &Args, LandRoot, &Pairs)
			.map_err(|Cause| {
				Enum::Refused(format!(
					"Rest WorkbenchBundle could not run: {Cause}"
				))
			})?;

	if Code != 0 {
		return Err(Enum::Refused(format!(
			"Rest WorkbenchBundle exited {Code} for buildId {}",
			Plan.BuildId
		)));
	}

	let Manifest_Path = Out_Dir.join("manifest.json");

	let Manifest_Digest = Validate_Manifest(&Out_Dir, &Manifest_Path, Plan)?;

	let Manifest_Text = Manifest_Path.to_string_lossy().into_owned();

	let Dir_Text = Out_Dir.to_string_lossy().into_owned();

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
		Plan.BuildId.clone(),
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
		Base:Plan.Base.clone(),

		Build_Id:Plan.BuildId.clone(),

		Cache_Key:Request.Cache_Key,

		Dir:Out_Dir,

		Manifest:Manifest_Path,

		Manifest_Digest,

		Mode:Plan.Mode.clone(),

		Request:Request_Path,

		Variant:Plan.Variant.clone(),
	})
}

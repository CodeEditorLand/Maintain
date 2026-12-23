//! # Build::Bundle: the Rest workbench bundle handoff
//!
//! ## Contract
//!
//! - `Request`: the `land.rest.bundle.request.v1` document written to
//!   `Element/Rest/Target/Bundle/request-<buildId>.json`.
//! - `Ensure(LandRoot, Decision, Environment, Rest, Release) -> Type<Handoff>`:
//!   computes the compiled Rest source digest and request cache key, writes the
//!   request, runs `Rest WorkbenchBundle --Request <path> --Out
//!   Element/Rest/Target/Bundle/<buildId>/<variant>`, validates the emitted
//!   manifest's schema, base, files, sha256 hashes, entry and runtime root,
//!   inserts
//!   `LAND_REST_BUNDLE_MANIFEST`, `LAND_REST_BUNDLE_DIR`,
//!   `LAND_REST_BUNDLE_VARIANT`, `LAND_REST_BUNDLE_BASE`,
//!   `LAND_REST_BUNDLE_BUILD_ID` and the cache/manifest digests into
//!   `Environment`, and returns the handoff.
//! - `MUST` refuse a non-bundled decision, a missing compiled Rest tree, a
//!   non-zero Rest exit, an unknown manifest schema, a missing or mismatched
//!   file/hash, and a missing or unlisted entry (mechanism: `Result` and the
//!   validation helpers).
//! - `MUST` require, in bundled mode, a manifest `base` equal to the plan
//!   base and a safe `runtime.vscodeFileRoot` under that base (mechanism:
//!   `Validate_Manifest` and `Safe_Url_Path`).
//! - `MUST` pass the same request and output paths to Rest that the request
//!   names (mechanism: `Request_Path`, `Out_Dir`).
//!
//! ## Limits
//!
//! - Does not implement Rest's compiler, graph plan or bundler; it invokes the
//!   Rest binary and validates its manifest.
//! - Does not scan entry/chunk text for undeclared `/Static/Application/vs/**`
//!   imports beyond the manifest's `runtime.vscodeFileRoot` check; Rest owns
//!   the bundle graph.
//! - Does not require the optional receipt file; the manifest is the handoff
//!   Sky consumes.
//!
//! Because: the Rest–Sky protocol makes Maintain the validator between Rest's
//! atomic publish and Sky's page build, so one module owns the request, the
//! Rest invocation, the manifest checks and the explicit environment handoff.

use std::{
	collections::{BTreeMap, BTreeSet, HashMap},
	path::{Component, Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{
	Build::Decision,
	Runtime::Error::{Enum, Result::Type},
};

/// The request schema Rest accepts.
pub const REQUEST_SCHEMA:&str = "land.rest.bundle.request.v1";

/// The manifest schema Rest publishes.
pub const MANIFEST_SCHEMA:&str = "land.rest.bundle.v1";

/// The request document Maintain writes for Rest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Request {
	/// `land.rest.bundle.request.v1`.
	#[serde(rename = "schema")]
	pub Schema:String,

	/// The deterministic plan build id.
	#[serde(rename = "buildId")]
	pub Build_Id:String,

	/// The resolved profile name.
	#[serde(rename = "profile")]
	pub Profile:String,

	/// The Route record's route/preset name.
	#[serde(rename = "route")]
	pub Route:String,

	/// `electron`, `browser`, `workbench` or `sessions`.
	#[serde(rename = "variant")]
	pub Variant:String,

	/// `bundled` or `modules`.
	#[serde(rename = "mode")]
	pub Mode:String,

	/// The logical Rest entry name (`workbench`).
	#[serde(rename = "entry")]
	pub Entry:String,

	/// The bundle root relative to the Land root.
	#[serde(rename = "outDir")]
	pub Out_Dir:String,

	/// The URL base the manifest and Sky page use.
	#[serde(rename = "baseUrl")]
	pub Base_Url:String,

	/// The Rest shims, in application order.
	#[serde(rename = "shims")]
	pub Shims:Vec<String>,

	/// The Sky overlays, in application order.
	#[serde(rename = "overlays")]
	pub Overlays:Vec<String>,

	/// Build defines carried by the request.
	#[serde(rename = "defines")]
	pub Defines:BTreeMap<String, String>,

	/// Module specifiers the bundle leaves external.
	#[serde(rename = "externals")]
	pub Externals:Vec<String>,

	/// The digest of the compiled Rest inputs.
	#[serde(rename = "sourceDigest")]
	pub Source_Digest:String,

	/// The digest of `sourceDigest` plus the request fields.
	#[serde(rename = "cacheKey")]
	pub Cache_Key:String,
}

/// What Maintain hands to Sky after a validated Rest bundle.
#[derive(Debug, Clone)]
pub struct Handoff {
	/// The plan build id.
	pub Build_Id:String,

	/// The resolved variant.
	pub Variant:String,

	/// The resolved mode (`bundled`).
	pub Mode:String,

	/// The URL base.
	pub Base:String,

	/// The absolute bundle directory.
	pub Dir:PathBuf,

	/// The absolute manifest path.
	pub Manifest:PathBuf,

	/// The absolute request path.
	pub Request:PathBuf,

	/// The SHA-256 of the manifest bytes.
	pub Manifest_Digest:String,

	/// The request cache key.
	pub Cache_Key:String,
}

/// Ensure the Rest bundle exists, validate its manifest, and hand it to Sky.
///
/// # Errors
///
/// Returns `Enum::Refused` when the decision is not bundled, the compiled Rest
/// tree is absent, Rest exits non-zero, or the manifest fails schema, file,
/// hash or entry validation.
pub fn Ensure(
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
		format!("Element/Rest/Target/Bundle/request-{}.json", Plan.Build_Id);

	let Out_Rel = format!(
		"Element/Rest/Target/Bundle/{}/{}",
		Plan.Build_Id, Plan.Variant
	);

	let Request_Path = LandRoot.join(&Request_Rel);

	let Out_Dir = LandRoot.join(&Out_Rel);

	let Source_Digest = Source_Digest(LandRoot)?;

	let mut Request = Request {
		Base_Url:Plan.Base.clone(),

		Build_Id:Plan.Build_Id.clone(),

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

	let Text = serde_json::to_string_pretty(&Request)
		.map_err(|Cause| {
			Enum::Refused(format!("bundle request serialise: {Cause}"))
		})?
		+ "\n";

	Hosted::File::WriteChanged::Fn(&Request_Path, &Text).map_err(|Cause| {
		Enum::Refused(format!(
			"bundle request {}: {Cause}",
			Request_Path.display()
		))
	})?;

	let Program = match Rest.trim().is_empty() {
		true => Constructive::Binary::Fn("Rest", LandRoot, Release),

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

	let Code = crate::Runtime::Command::Stream::Fn(
		&Program, &Args, LandRoot, &Pairs,
	)
	.map_err(|Cause| {
		Enum::Refused(format!("Rest WorkbenchBundle could not run: {Cause}"))
	})?;

	if Code != 0 {
		return Err(Enum::Refused(format!(
			"Rest WorkbenchBundle exited {Code} for buildId {}",
			Plan.Build_Id
		)));
	}

	let Manifest_Path = Out_Dir.join("manifest.json");

	let Manifest_Digest =
		Validate_Manifest(&Out_Dir, &Manifest_Path, Plan)?;

	let Manifest_Text = Manifest_Path.to_string_lossy().into_owned();

	let Dir_Text = Out_Dir.to_string_lossy().into_owned();

	let Request_Text = Request_Path.to_string_lossy().into_owned();

	Environment.insert(
		String::from("LAND_REST_BUNDLE_MANIFEST"),
		Manifest_Text,
	);

	Environment.insert(String::from("LAND_REST_BUNDLE_DIR"), Dir_Text);

	Environment.insert(
		String::from("LAND_REST_BUNDLE_VARIANT"),
		Plan.Variant.clone(),
	);

	Environment.insert(
		String::from("LAND_REST_BUNDLE_BASE"),
		Plan.Base.clone(),
	);

	Environment.insert(
		String::from("LAND_REST_BUNDLE_BUILD_ID"),
		Plan.Build_Id.clone(),
	);

	Environment.insert(
		String::from("LAND_REST_BUNDLE_REQUEST"),
		Request_Text,
	);

	Environment.insert(
		String::from("LAND_REST_BUNDLE_MODE"),
		Plan.Mode.clone(),
	);

	Environment.insert(
		String::from("LandBundleCacheKey"),
		Request.Cache_Key.clone(),
	);

	Environment.insert(
		String::from("LandBundleManifestDigest"),
		Manifest_Digest.clone(),
	);

	Ok(Handoff {
		Base:Plan.Base.clone(),

		Build_Id:Plan.Build_Id.clone(),

		Cache_Key:Request.Cache_Key,

		Dir:Out_Dir,

		Manifest:Manifest_Path,

		Manifest_Digest,

		Mode:Plan.Mode.clone(),

		Request:Request_Path,

		Variant:Plan.Variant.clone(),
	})
}

/// Digest the compiled Rest inputs: `out`, extensions, product and manifest.
fn Source_Digest(LandRoot:&Path) -> Type<String> {

	let Rest = LandRoot.join("Element/Rest/Target/Microsoft/VSCode");

	let Out = Rest.join("out");

	if !Out.is_dir() {
		return Err(Enum::Refused(format!(
			"Rest compiled tree absent at {}: run Rest server before \
			 WorkbenchBundle",
			Out.display()
		)));
	}

	let mut Parts:Vec<String> = vec![Store::Publish::Digest(&Out)
		.map_err(|Cause| {
			Enum::Refused(format!("Rest out digest: {Cause}"))
		})?];

	for Name in
		["product.json", "extensions.manifest.json", "node_modules.asar"]
	{
		let At = Rest.join(Name);

		if At.is_file() {
			Parts.push(Store::Publish::Digest(&At).map_err(|Cause| {
				Enum::Refused(format!("Rest {Name} digest: {Cause}"))
			})?);
		}
	}

	let Extensions = Rest.join("extensions");

	if Extensions.is_dir() {
		Parts.push(Store::Publish::Digest(&Extensions).map_err(|Cause| {
			Enum::Refused(format!("Rest extensions digest: {Cause}"))
		})?);
	}

	Ok(Kernel::Identity::Digest_Of(&Parts.join("|")))
}

/// Digest the request fields plus `sourceDigest`.
fn Cache_Key(Request:&Request) -> String {

	let mut Parts:Vec<String> = vec![
		Request.Schema.clone(),
		Request.Build_Id.clone(),
		Request.Profile.clone(),
		Request.Route.clone(),
		Request.Variant.clone(),
		Request.Mode.clone(),
		Request.Entry.clone(),
		Request.Out_Dir.clone(),
		Request.Base_Url.clone(),
		Request.Source_Digest.clone(),
	];

	Parts.extend(Request.Shims.iter().cloned());

	Parts.extend(Request.Overlays.iter().cloned());

	Parts.extend(Request.Externals.iter().cloned());

	for (Key, Value) in &Request.Defines {
		Parts.push(format!("{Key}={Value}"));
	}

	Projective::File::Digest_Of(&Parts.join("|"))
}

/// Validate the manifest schema, files, hashes and entry, returning its digest.
fn Validate_Manifest(
	Out_Dir:&Path,

	Manifest_Path:&Path,

	Plan:&Decision::Struct,
) -> Type<String> {

	let Text = std::fs::read_to_string(Manifest_Path).map_err(|Cause| {
		Enum::Refused(format!(
			"bundle manifest {}: {Cause}",
			Manifest_Path.display()
		))
	})?;

	let Value:serde_json::Value =
		serde_json::from_str(&Text).map_err(|Cause| {
			Enum::Refused(format!(
				"bundle manifest {}: not JSON: {Cause}",
				Manifest_Path.display()
			))
		})?;

	let Schema = Value
		.get("schema")
		.and_then(serde_json::Value::as_str)
		.unwrap_or("");

	if Schema != MANIFEST_SCHEMA {
		return Err(Enum::Refused(format!(
			"bundle manifest schema `{Schema}` is not `{MANIFEST_SCHEMA}`"
		)));
	}

	for (Key, Expected) in [
		("buildId", Plan.Build_Id.as_str()),
		("variant", Plan.Variant.as_str()),
		("mode", Plan.Mode.as_str()),
	] {
		if let Some(Found) =
			Value.get(Key).and_then(serde_json::Value::as_str)
		{
			if Found != Expected {
				return Err(Enum::Refused(format!(
					"bundle manifest {Key} `{Found}` does not match plan \
					 `{Expected}`"
				)));
			}
		}
	}

	let Files = Value
		.get("files")
		.and_then(serde_json::Value::as_array)
		.ok_or_else(|| {
			Enum::Refused(String::from("bundle manifest has no files array"))
		})?;

	let mut Paths:BTreeSet<String> = BTreeSet::new();

	for Each in Files {
		let Relative = Each
			.get("path")
			.and_then(serde_json::Value::as_str)
			.ok_or_else(|| {
				Enum::Refused(String::from(
					"bundle manifest file row has no path",
				))
			})?;

		if !Safe_Relative(Relative) {
			return Err(Enum::Refused(format!(
				"bundle manifest file path `{Relative}` is not relative"
			)));
		}

		let Sha = Each
			.get("sha256")
			.and_then(serde_json::Value::as_str)
			.ok_or_else(|| {
				Enum::Refused(format!(
					"bundle manifest file `{Relative}` has no sha256"
				))
			})?;

		let At = Out_Dir.join(Relative);

		if !At.is_file() {
			return Err(Enum::Refused(format!(
				"bundle manifest file `{Relative}` is missing at {}",
				At.display()
			)));
		}

		let Bytes = std::fs::read(&At).map_err(|Cause| {
			Enum::Refused(format!(
				"bundle manifest file `{Relative}` unreadable: {Cause}"
			))
		})?;

		let Actual = Kernel::Identity::Digest_Bytes(&Bytes);

		if !Actual.eq_ignore_ascii_case(Sha) {
			return Err(Enum::Refused(format!(
				"bundle manifest file `{Relative}` sha256 mismatch: \
				 manifest {Sha}, actual {Actual}"
			)));
		}

		Paths.insert(Relative.to_string());
	}

	let Entry = Value
		.get("entry")
		.and_then(serde_json::Value::as_str)
		.filter(|Each| !Each.is_empty())
		.ok_or_else(|| {
			Enum::Refused(String::from("bundle manifest has no entry"))
		})?;

	if !Safe_Relative(Entry) {
		return Err(Enum::Refused(format!(
			"bundle manifest entry `{Entry}` is not relative"
		)));
	}

	let Entry_Path = Out_Dir.join(Entry);

	if !Entry_Path.is_file() {
		return Err(Enum::Refused(format!(
			"bundle manifest entry `{Entry}` is missing at {}",
			Entry_Path.display()
		)));
	}

	if !Paths.contains(Entry) {
		return Err(Enum::Refused(format!(
			"bundle manifest entry `{Entry}` is not listed in files"
		)));
	}

	if Plan.Mode == "bundled" {
		let Base = Value
			.get("base")
			.and_then(serde_json::Value::as_str)
			.filter(|Each| !Each.is_empty())
			.ok_or_else(|| {
				Enum::Refused(String::from("bundle manifest has no base"))
			})?;

		if !Safe_Url_Path(Base) || !Base.ends_with('/') {
			return Err(Enum::Refused(format!(
				"bundle manifest base `{Base}` is not an absolute URL path \
				 ending in `/`"
			)));
		}

		if Base != Plan.Base.as_str() {
			return Err(Enum::Refused(format!(
				"bundle manifest base `{Base}` does not match plan `{}`",
				Plan.Base
			)));
		}

		let RootRaw = Value
			.get("runtime")
			.and_then(|Each| Each.get("vscodeFileRoot"))
			.and_then(serde_json::Value::as_str)
			.filter(|Each| !Each.is_empty())
			.ok_or_else(|| {
				Enum::Refused(String::from(
					"bundle manifest has no runtime.vscodeFileRoot",
				))
			})?;

		let Root = if RootRaw.starts_with('/') {
			RootRaw.to_string()
		} else {
			format!(
				"{Base}{}",
				RootRaw.strip_prefix("./").unwrap_or(RootRaw)
			)
		};

		if !Safe_Url_Path(&Root) {
			return Err(Enum::Refused(format!(
				"bundle manifest runtime.vscodeFileRoot `{Root}` is not a \
				 safe URL path"
			)));
		}

		if !Root.starts_with(Base) {
			return Err(Enum::Refused(format!(
				"bundle manifest runtime.vscodeFileRoot `{Root}` must be \
				 under base `{Base}` in bundled mode"
			)));
		}
	}

	Ok(Kernel::Identity::Digest_Bytes(Text.as_bytes()))
}

/// Whether `Relative` is a safe path below the bundle directory.
fn Safe_Relative(Relative:&str) -> bool {

	if Relative.is_empty()
		|| Relative.starts_with('/')
		|| Relative.starts_with('\\')
	{
		return false;
	}

	let Path = Path::new(Relative);

	if Path.is_absolute() {
		return false;
	}

	Path.components()
		.all(|Each| matches!(Each, Component::Normal(_)))
}

/// Whether `Value` is a safe absolute URL path with no `.`/`..` segments.
fn Safe_Url_Path(Value:&str) -> bool {
	if !Value.starts_with('/') {
		return false;
	}

	Value.bytes().all(|Each| {
		Each.is_ascii_alphanumeric()
			|| matches!(Each, b'.' | b'_' | b'~' | b'-' | b'/')
	}) && Value
		.split('/')
		.all(|Segment| Segment != "." && Segment != "..")
}

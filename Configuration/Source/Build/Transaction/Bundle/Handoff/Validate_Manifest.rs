//! # Build::Transaction::Bundle::Handoff::Validate_Manifest: Validate the manifest schema, files, hashes and entry, returning its digest.

/// Validate the manifest schema, files, hashes and entry, returning its digest.
pub(crate) fn Fn(
	Out_Directory: &Path,

	Manifest_Path: &Path,

	Plan: &Decision::ContractDecisionRow,
) -> ErrorResultType<String> {
	let (Manifest_Digest, _) = Hosted::Digest::Stream::Read(Manifest_Path)
		.map_err(|Cause| {
			RuntimeErrorEnum::Refused(format!(
				"bundle manifest {}: {Cause}",
				Manifest_Path.display()
			))
		})?;

	let Handle = std::fs::File::open(Manifest_Path).map_err(|Cause| {
		RuntimeErrorEnum::Refused(format!(
			"bundle manifest {}: {Cause}",
			Manifest_Path.display()
		))
	})?;

	let Value: serde_json::Value = serde_json::from_reader(
		std::io::BufReader::new(Handle),
	)
	.map_err(|Cause| {
		RuntimeErrorEnum::Refused(format!(
			"bundle manifest {}: not JSON: {Cause}",
			Manifest_Path.display()
		))
	})?;

	let Schema = M!(Texted(Value, "schema", ""));

	if Schema != MANIFEST_SCHEMA {
		return Err(RuntimeErrorEnum::Refused(format!(
			"bundle manifest schema `{Schema}` is not `{MANIFEST_SCHEMA}`"
		)));
	}

	for (Key, Expected) in [
		("buildID", Plan.BuildID.as_str()),
		("variant", Plan.Variant.as_str()),
		("mode", Plan.Mode.as_str()),
	] {
		if let Some(Found) = M!(Value |> Key(Key) |> Texted) {
			if Found != Expected {
				return Err(RuntimeErrorEnum::Refused(format!(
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
			RuntimeErrorEnum::Refused(String::from(
				"bundle manifest has no files array",
			))
		})?;

	let mut Paths: BBTreeSet<String> = BBTreeSet::new();

	for Each in Files {
		let Relative =
			Hosted::JSON::Field::Str::Fn(Each, "path").ok_or_else(|| {
				RuntimeErrorEnum::Refused(String::from(
					"bundle manifest file row has no path",
				))
			})?;

		if !Safe_Relative(Relative) {
			return Err(RuntimeErrorEnum::Refused(format!(
				"bundle manifest file path `{Relative}` is not relative"
			)));
		}

		let SHA =
			Hosted::JSON::Field::Str::Fn(Each, "sha256").ok_or_else(|| {
				RuntimeErrorEnum::Refused(format!(
					"bundle manifest file `{Relative}` has no sha256"
				))
			})?;

		let At = Out_Directory.join(Relative);

		if !At.is_file() {
			return Err(RuntimeErrorEnum::Refused(format!(
				"bundle manifest file `{Relative}` is missing at {}",
				At.display()
			)));
		}

		let (Actual, _) =
			Hosted::Digest::Stream::Read(&At).map_err(|Cause| {
				RuntimeErrorEnum::Refused(format!(
					"bundle manifest file `{Relative}` unreadable: {Cause}"
				))
			})?;

		if !Actual.eq_ignore_ascii_case(SHA) {
			return Err(RuntimeErrorEnum::Refused(format!(
				"bundle manifest file `{Relative}` sha256 mismatch: \
				 manifest {SHA}, actual {Actual}"
			)));
		}

		Paths.insert(Relative.to_string());
	}

	let Entry = Hosted::JSON::Field::Str::Fn(&Value, "entry")
		.filter(|Each| !Each.is_empty())
		.ok_or_else(|| {
			RuntimeErrorEnum::Refused(String::from(
				"bundle manifest has no entry",
			))
		})?;

	if !Safe_Relative(Entry) {
		return Err(RuntimeErrorEnum::Refused(format!(
			"bundle manifest entry `{Entry}` is not relative"
		)));
	}

	let Entry_Path = Out_Directory.join(Entry);

	if !Entry_Path.is_file() {
		return Err(RuntimeErrorEnum::Refused(format!(
			"bundle manifest entry `{Entry}` is missing at {}",
			Entry_Path.display()
		)));
	}

	if !Paths.contains(Entry) {
		return Err(RuntimeErrorEnum::Refused(format!(
			"bundle manifest entry `{Entry}` is not listed in files"
		)));
	}

	if Plan.Mode == "bundled" {
		let Base = Hosted::JSON::Field::Str::Fn(&Value, "base")
			.filter(|Each| !Each.is_empty())
			.ok_or_else(|| {
				RuntimeErrorEnum::Refused(String::from(
					"bundle manifest has no base",
				))
			})?;

		if !Safe_URL_Path(Base) || !Base.ends_with('/') {
			return Err(RuntimeErrorEnum::Refused(format!(
				"bundle manifest base `{Base}` is not an absolute URL path \
				 ending in `/`"
			)));
		}

		if Base != Plan.Base.as_str() {
			return Err(RuntimeErrorEnum::Refused(format!(
				"bundle manifest base `{Base}` does not match plan `{}`",
				Plan.Base
			)));
		}

		let RootRaw = Value
			.get("runtime")
			.and_then(|Each| {
				Hosted::JSON::Field::Str::Fn(Each, "vscodeFileRoot")
			})
			.filter(|Each| !Each.is_empty())
			.ok_or_else(|| {
				RuntimeErrorEnum::Refused(String::from(
					"bundle manifest has no runtime.vscodeFileRoot",
				))
			})?;

		let Root = if RootRaw.starts_with('/') {
			RootRaw.to_string()
		} else {
			format!("{Base}{}", RootRaw.strip_prefix("./").unwrap_or(RootRaw))
		};

		if !Safe_URL_Path(&Root) {
			return Err(RuntimeErrorEnum::Refused(format!(
				"bundle manifest runtime.vscodeFileRoot `{Root}` is not a \
				 safe URL path"
			)));
		}

		if !Root.starts_with(Base) {
			return Err(RuntimeErrorEnum::Refused(format!(
				"bundle manifest runtime.vscodeFileRoot `{Root}` must be \
				 under base `{Base}` in bundled mode"
			)));
		}
	}

	Ok(Manifest_Digest)
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Build::{
	Contract::Decision,
	Transaction::Bundle::{
		Contract::{
			Handoff::ContractHandoff as Handoff,
			ManifestSchema::Const as MANIFEST_SCHEMA,
		},
		Handoff::{
			Safe_Relative::Fn as Safe_Relative,
			Safe_URL_Path::Fn as Safe_URL_Path,
		},
	},
};
use self::Fn as Validate_Manifest;

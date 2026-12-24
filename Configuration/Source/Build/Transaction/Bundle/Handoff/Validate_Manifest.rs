//! # Build::Transaction::Bundle::Handoff::Validate_Manifest: Validate the manifest schema, files, hashes and entry, returning its digest.

/// Validate the manifest schema, files, hashes and entry, returning its digest.
pub(crate) fn Fn(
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

	let Schema =
		Value.get("schema").and_then(serde_json::Value::as_str).unwrap_or("");

	if Schema != MANIFEST_SCHEMA {
		return Err(Enum::Refused(format!(
			"bundle manifest schema `{Schema}` is not `{MANIFEST_SCHEMA}`"
		)));
	}

	for (Key, Expected) in [
		("buildId", Plan.BuildId.as_str()),
		("variant", Plan.Variant.as_str()),
		("mode", Plan.Mode.as_str()),
	] {
		if let Some(Found) = Value.get(Key).and_then(serde_json::Value::as_str)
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

		let Actual = Kernel::Identity::DigestBytes::Fn(&Bytes);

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
			format!("{Base}{}", RootRaw.strip_prefix("./").unwrap_or(RootRaw))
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

	Ok(Kernel::Identity::DigestBytes::Fn(Text.as_bytes()))
}

use std::{
	collections::{BTreeMap, BTreeSet, HashMap},
	path::{Component, Path, PathBuf},
};
use serde::{Deserialize, Serialize};
use crate::{
	Build::Contract::Decision,
	Runtime::Error::{Enum, Result::Type},
};

use self::Fn as Validate_Manifest;
use crate::Build::Transaction::Bundle::Contract::RequestSchema::Const as REQUEST_SCHEMA;
use crate::Build::Transaction::Bundle::Contract::ManifestSchema::Const as MANIFEST_SCHEMA;
use crate::Build::Transaction::Bundle::Contract::Request::Struct as Request;
use crate::Build::Transaction::Bundle::Contract::Handoff::Struct as Handoff;
use crate::Build::Transaction::Bundle::Handoff::Ensure::Fn as Ensure;
use crate::Build::Transaction::Bundle::Handoff::Source_Digest::Fn as Source_Digest;
use crate::Build::Transaction::Bundle::Handoff::Cache_Key::Fn as Cache_Key;
use crate::Build::Transaction::Bundle::Handoff::Safe_Relative::Fn as Safe_Relative;
use crate::Build::Transaction::Bundle::Handoff::Safe_Url_Path::Fn as Safe_Url_Path;

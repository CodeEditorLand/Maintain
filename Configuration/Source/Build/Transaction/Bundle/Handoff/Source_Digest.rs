//! # Build::Transaction::Bundle::Handoff::Source_Digest: Digest the compiled Rest inputs: `out`, extensions, product and manifest.

/// Digest the compiled Rest inputs: `out`, extensions, product and manifest.
pub(crate) fn Fn(LandRoot:&Path) -> Type<String> {
	let Rest = LandRoot.join("Element/Rest/Target/Microsoft/VSCode");

	let Out = Rest.join("out");

	if !Out.is_dir() {
		return Err(Enum::Refused(format!(
			"Rest compiled tree absent at {}: run Rest server before \
			 WorkbenchBundle",
			Out.display()
		)));
	}

	let mut Parts:Vec<String> =
		vec![Store::Runtime::Publish::Digest::Fn(&Out).map_err(|Cause| {
			Enum::Refused(format!("Rest out digest: {Cause}"))
		})?];

	for Name in
		["product.json", "extensions.manifest.json", "node_modules.asar"]
	{
		let At = Rest.join(Name);

		if At.is_file() {
			Parts.push(Store::Runtime::Publish::Digest::Fn(&At).map_err(
				|Cause| Enum::Refused(format!("Rest {Name} digest: {Cause}")),
			)?);
		}
	}

	let Extensions = Rest.join("extensions");

	if Extensions.is_dir() {
		Parts.push(Store::Runtime::Publish::Digest::Fn(&Extensions).map_err(
			|Cause| Enum::Refused(format!("Rest extensions digest: {Cause}")),
		)?);
	}

	Ok(Kernel::Identity::DigestOf::Fn(&Parts.join("|")))
}

use std::{
	collections::{BTreeMap, BTreeSet, HashMap},
	path::{Component, Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::{
		Contract::Decision,
		Transaction::Bundle::{
			Contract::{
				Handoff::Struct as Handoff,
				ManifestSchema::Const as MANIFEST_SCHEMA,
				Request::Struct as Request,
				RequestSchema::Const as REQUEST_SCHEMA,
			},
			Handoff::{
				Cache_Key::Fn as Cache_Key,
				Ensure::Fn as Ensure,
				Safe_Relative::Fn as Safe_Relative,
				Safe_URL_Path::Fn as Safe_URL_Path,
				Validate_Manifest::Fn as Validate_Manifest,
			},
		},
	},
};
use self::Fn as Source_Digest;

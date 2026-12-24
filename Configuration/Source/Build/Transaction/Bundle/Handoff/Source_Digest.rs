//! # Build::Transaction::Bundle::Handoff::Source_Digest: Digest the compiled Rest inputs: `out`, extensions, product and manifest.

use std::{
	collections::{BTreeMap, BTreeSet, HashMap},
	path::{Component, Path, PathBuf},
};
use serde::{Deserialize, Serialize};
use crate::{
	Build::Contract::Decision,
	Runtime::Error::{Enum, Result::Type},
};

use self::Fn as Source_Digest;
use crate::Build::Transaction::Bundle::Contract::RequestSchema::Const as REQUEST_SCHEMA;
use crate::Build::Transaction::Bundle::Contract::ManifestSchema::Const as MANIFEST_SCHEMA;
use crate::Build::Transaction::Bundle::Contract::Request::Struct as Request;
use crate::Build::Transaction::Bundle::Contract::Handoff::Struct as Handoff;
use crate::Build::Transaction::Bundle::Handoff::Ensure::Fn as Ensure;
use crate::Build::Transaction::Bundle::Handoff::Cache_Key::Fn as Cache_Key;
use crate::Build::Transaction::Bundle::Handoff::Validate_Manifest::Fn as Validate_Manifest;
use crate::Build::Transaction::Bundle::Handoff::Safe_Relative::Fn as Safe_Relative;
use crate::Build::Transaction::Bundle::Handoff::Safe_Url_Path::Fn as Safe_Url_Path;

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
			Parts.push(Store::Runtime::Publish::Digest::Fn(&At).map_err(|Cause| {
				Enum::Refused(format!("Rest {Name} digest: {Cause}"))
			})?);
		}
	}

	let Extensions = Rest.join("extensions");

	if Extensions.is_dir() {
		Parts.push(Store::Runtime::Publish::Digest::Fn(&Extensions).map_err(|Cause| {
			Enum::Refused(format!("Rest extensions digest: {Cause}"))
		})?);
	}

	Ok(Kernel::Identity::DigestOf::Fn(&Parts.join("|")))
}

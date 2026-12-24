//! # Build::Transaction::Bundle::Handoff::Cache_Key: Digest the request fields plus `sourceDigest`.

use std::{
	collections::{BTreeMap, BTreeSet, HashMap},
	path::{Component, Path, PathBuf},
};
use serde::{Deserialize, Serialize};
use crate::{
	Build::Contract::Decision,
	Runtime::Error::{Enum, Result::Type},
};

use self::Fn as Cache_Key;
use crate::Build::Transaction::Bundle::Contract::RequestSchema::Const as REQUEST_SCHEMA;
use crate::Build::Transaction::Bundle::Contract::ManifestSchema::Const as MANIFEST_SCHEMA;
use crate::Build::Transaction::Bundle::Contract::Request::Struct as Request;
use crate::Build::Transaction::Bundle::Contract::Handoff::Struct as Handoff;
use crate::Build::Transaction::Bundle::Handoff::Ensure::Fn as Ensure;
use crate::Build::Transaction::Bundle::Handoff::Source_Digest::Fn as Source_Digest;
use crate::Build::Transaction::Bundle::Handoff::Validate_Manifest::Fn as Validate_Manifest;
use crate::Build::Transaction::Bundle::Handoff::Safe_Relative::Fn as Safe_Relative;
use crate::Build::Transaction::Bundle::Handoff::Safe_Url_Path::Fn as Safe_Url_Path;

/// Digest the request fields plus `sourceDigest`.
pub(crate) fn Fn(Request:&Request) -> String {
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

	Projective::File::Digest_Of::Fn(&Parts.join("|"))
}

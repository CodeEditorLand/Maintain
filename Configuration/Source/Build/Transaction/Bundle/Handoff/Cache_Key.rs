//! # Build::Transaction::Bundle::Handoff::Cache_Key: Digest the request fields plus `sourceDigest`.

/// Digest the request fields plus `sourceDigest`.
pub(crate) fn Fn(Request:&Request) -> String {
	let mut Parts:Vec<String> = vec![
		Request.Schema.clone(),
		Request.Build_ID.clone(),
		Request.Profile.clone(),
		Request.Route.clone(),
		Request.Variant.clone(),
		Request.Mode.clone(),
		Request.Entry.clone(),
		Request.Out_Directory.clone(),
		Request.Base_URL.clone(),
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
				Ensure::Fn as Ensure,
				Safe_Relative::Fn as Safe_Relative,
				Safe_URL_Path::Fn as Safe_URL_Path,
				Source_Digest::Fn as Source_Digest,
				Validate_Manifest::Fn as Validate_Manifest,
			},
		},
	},
};
use self::Fn as Cache_Key;

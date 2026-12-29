//! # Build::Transaction::Bundle::Contract::Handoff: What Maintain hands to Sky after a validated Rest bundle.

/// What Maintain hands to Sky after a validated Rest bundle.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The plan build id.
	pub Build_ID:String,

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
				ManifestSchema::Const as MANIFEST_SCHEMA,
				Request::Struct as Request,
				RequestSchema::Const as REQUEST_SCHEMA,
			},
			Handoff::{
				Cache_Key::Fn as Cache_Key,
				Ensure::Fn as Ensure,
				Safe_Relative::Fn as Safe_Relative,
				Safe_URL_Path::Fn as Safe_URL_Path,
				Source_Digest::Fn as Source_Digest,
				Validate_Manifest::Fn as Validate_Manifest,
			},
		},
	},
};
use self::Struct as Handoff;

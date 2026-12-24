//! # Build::Transaction::Bundle::Contract::Handoff: What Maintain hands to Sky after a validated Rest bundle.

/// What Maintain hands to Sky after a validated Rest bundle.
#[derive(Debug, Clone)]
pub struct Struct {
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

use std::{
	collections::{BTreeMap, BTreeSet, HashMap},
	path::{Component, Path, PathBuf},
};
use serde::{Deserialize, Serialize};
use crate::{
	Build::Contract::Decision,
	Runtime::Error::{Enum, Result::Type},
};

use self::Struct as Handoff;
use crate::Build::Transaction::Bundle::Contract::RequestSchema::Const as REQUEST_SCHEMA;
use crate::Build::Transaction::Bundle::Contract::ManifestSchema::Const as MANIFEST_SCHEMA;
use crate::Build::Transaction::Bundle::Contract::Request::Struct as Request;
use crate::Build::Transaction::Bundle::Handoff::Ensure::Fn as Ensure;
use crate::Build::Transaction::Bundle::Handoff::Source_Digest::Fn as Source_Digest;
use crate::Build::Transaction::Bundle::Handoff::Cache_Key::Fn as Cache_Key;
use crate::Build::Transaction::Bundle::Handoff::Validate_Manifest::Fn as Validate_Manifest;
use crate::Build::Transaction::Bundle::Handoff::Safe_Relative::Fn as Safe_Relative;
use crate::Build::Transaction::Bundle::Handoff::Safe_Url_Path::Fn as Safe_Url_Path;

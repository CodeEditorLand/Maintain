//! # Build::Transaction::Bundle::Contract::Request: The request document Maintain writes for Rest.

/// The request document Maintain writes for Rest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// `land.rest.bundle.request.v1`.
	#[serde(rename = "schema")]
	pub Schema:String,

	/// The deterministic plan build id.
	#[serde(rename = "buildID")]
	pub Build_ID:String,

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
	pub Out_Directory:String,

	/// The URL base the manifest and Sky page use.
	#[serde(rename = "baseURL")]
	pub Base_URL:String,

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
use self::Struct as Request;

//! # Build::Transaction::Bundle::Contract::Request: The request document Maintain writes for Rest.

/// The request document Maintain writes for Rest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractRequestRow {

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
	pub Defines:BBTreeMap<String, String>,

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

use bbtree::unsync::BBTreeMap;

use serde::{
	Deserialize,
	Serialize,
};

use crate::Build::{
	Transaction::Bundle::{
		Handoff::{
			Cache_Key::Fn as Cache_Key,
			Source_Digest::Fn as Source_Digest,
		},
	},
};

use self::ContractRequestRow as Request;

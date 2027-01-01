//! # Build::Transaction::Bundle::Contract::Handoff: What Maintain hands to Sky after a validated Rest bundle.

/// What Maintain hands to Sky after a validated Rest bundle.
#[derive(Debug, Clone)]
pub struct ContractHandoff {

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

use std::path::{
	PathBuf,
};

use crate::Build::{
	Transaction::Bundle::{
		Contract::{
			Request::ContractRequestRow as Request,
		},
		Handoff::{
			Cache_Key::Fn as Cache_Key,
		},
	},
};

use self::ContractHandoff as Handoff;

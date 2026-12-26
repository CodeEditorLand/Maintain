//! # Build::Contract::Manifest::Meta: the nested package table

/// The metadata within the `package` section.
#[derive(Deserialize, Debug)]
pub(super) struct Struct {

	/// The version string of the package.
	#[serde(rename = "version")]
	pub(super) Version:String,
}

use serde::Deserialize;

//! # Build::Driver::Verify::Manifest: The verification manifest document.

/// The verification manifest document.
#[derive(Debug, Serialize)]
pub(crate) struct VerifyManifestRow<'a> {

	/// The manifest body.
	#[serde(flatten)]
	pub(super) Body:Body<'a>,

	/// The digest of the serialised body.
	pub(super) Digest:String,
}

use serde::Serialize;

use crate::Build::Driver::Verify::{
	Body::VerifyBodyRow as Body,
};

use self::VerifyManifestRow as Manifest;

//! # Build::Driver::Verify::Manifest: The verification manifest document.

/// The verification manifest document.
#[derive(Debug, Serialize)]
pub(crate) struct Struct<'a> {

	/// The manifest body.
	#[serde(flatten)]
	pub(super) Body:Body<'a>,

	/// The digest of the serialised body.
	pub(super) Digest:String,
}

use std::{collections::HashMap, fs, path::Path};

use serde::Serialize;

use crate::{
	Build::Driver::Verify::{
		Allow_Noop::Fn as Allow_Noop,
		Body::Struct as Body,
		Destination::Const as Destination,
		Discard::Const as Discard,
		Fn,
		IPC::Struct as IPC,
		Producer::Const as Producer,
		Resources::Struct as Resources,
	},
	Runtime::Error::{Enum, Result::Type},
};

use self::Struct as Manifest;

//! # Build::Driver::Verify::Manifest: The verification manifest document.

use std::{collections::HashMap, fs, path::Path};
use serde::Serialize;
use crate::{
	Build::Resolution::Route::Table::Route_Row::Struct,
	Runtime::Error::{Enum, Result::Type},
};

use self::Struct as Manifest;
use crate::Build::Driver::Verify::Destination::Const as Destination;
use crate::Build::Driver::Verify::Producer::Const as Producer;
use crate::Build::Driver::Verify::Discard::Const as Discard;
use crate::Build::Driver::Verify::Resources::Struct as Resources;
use crate::Build::Driver::Verify::Ipc::Struct as Ipc;
use crate::Build::Driver::Verify::Body::Struct as Body;
use crate::Build::Driver::Verify::Fn as Fn;
use crate::Build::Driver::Verify::Allow_Noop::Fn as Allow_Noop;

/// The verification manifest document.
#[derive(Debug, Serialize)]
pub(crate) struct Struct<'a> {
	/// The manifest body.
	#[serde(flatten)]
	Body:Body<'a>,

	/// The digest of the serialised body.
	Digest:String,
}

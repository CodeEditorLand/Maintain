//! # Build::Driver::Verify::Body: The verification manifest body (everything the digest covers).

use std::{collections::HashMap, fs, path::Path};
use serde::Serialize;
use crate::{
	Build::Resolution::Route::Table::Route_Row::Struct,
	Runtime::Error::{Enum, Result::Type},
};

use self::Struct as Body;
use crate::Build::Driver::Verify::Destination::Const as Destination;
use crate::Build::Driver::Verify::Producer::Const as Producer;
use crate::Build::Driver::Verify::Discard::Const as Discard;
use crate::Build::Driver::Verify::Resources::Struct as Resources;
use crate::Build::Driver::Verify::Ipc::Struct as Ipc;
use crate::Build::Driver::Verify::Manifest::Struct as Manifest;
use crate::Build::Driver::Verify::Fn as Fn;
use crate::Build::Driver::Verify::Allow_Noop::Fn as Allow_Noop;

/// The verification manifest body (everything the digest covers).
#[derive(Debug, Serialize)]
pub(crate) struct Struct<'a> {
	/// The generator that wrote this file.
	Producer:&'static str,

	/// The resolved profile name.
	Profile:&'a str,

	/// The Route preset the profile resolved to.
	Preset:&'a str,

	/// The shell variant of the Route row.
	Variant:&'a str,

	/// The product identity (`nameShort`).
	Product:&'a str,

	/// The route banner the app log must carry.
	RouteBanner:String,

	/// The token expected in the document title or app log.
	DocumentMarker:&'a str,

	/// Resource expectations.
	Resources:Resources<'a>,

	/// The expected sidecar mode (`none` or `node`).
	Sidecars:&'static str,

	/// IPC expectations.
	Ipc:Ipc<'a>,
}

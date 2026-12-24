//! # Build::Driver::Verify::Body: The verification manifest body (everything the digest covers).

use std::{collections::HashMap, fs, path::Path};
use serde::Serialize;
use crate::{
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
	pub(super) Producer:&'static str,

	/// The resolved profile name.
	pub(super) Profile:&'a str,

	/// The Route preset the profile resolved to.
	pub(super) Preset:&'a str,

	/// The shell variant of the Route row.
	pub(super) Variant:&'a str,

	/// The product identity (`nameShort`).
	pub(super) Product:&'a str,

	/// The route banner the app log must carry.
	pub(super) RouteBanner:String,

	/// The token expected in the document title or app log.
	pub(super) DocumentMarker:&'a str,

	/// Resource expectations.
	pub(super) Resources:Resources<'a>,

	/// The expected sidecar mode (`none` or `node`).
	pub(super) Sidecars:&'static str,

	/// IPC expectations.
	pub(super) Ipc:Ipc<'a>,
}

//! # Build::Driver::Verify::Body: The verification manifest body (everything the digest covers).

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

	/// The typed build version metadata.
	pub(super) BuildInfo:&'a Identity::BuildInfo::Struct,

	/// The route banner the app log must carry.
	pub(super) RouteBanner:String,

	/// The token expected in the document title or app log.
	pub(super) DocumentMarker:&'a str,

	/// Resource expectations.
	pub(super) Resources:Resources<'a>,

	/// The expected sidecar mode (`none` or `node`).
	pub(super) Sidecars:&'static str,

	/// IPC expectations.
	pub(super) IPC:IPC<'a>,
}

use std::{collections::HashMap, fs, path::Path};

use serde::Serialize;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::Driver::Verify::{
		Allow_Noop::Fn as Allow_Noop,
		Destination::Const as Destination,
		Discard::Const as Discard,
		Fn,
		IPC::Struct as IPC,
		Manifest::Struct as Manifest,
		Producer::Const as Producer,
		Resources::Struct as Resources,
	},
};
use self::Struct as Body;

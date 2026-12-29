//! # Build::Driver::Verify::IPC: IPC expectations recorded in the verification manifest.

/// IPC expectations recorded in the verification manifest.
#[derive(Debug, Serialize)]
pub(crate) struct Struct<'a> {
	/// DEV:IPC done names allowed to log `ok=false`.
	pub(super) AllowNoop:&'a [String],
}

use std::{collections::HashMap, fs, path::Path};

use serde::Serialize;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::Driver::Verify::{
		Allow_Noop::Fn as Allow_Noop,
		Body::Struct as Body,
		Destination::Const as Destination,
		Discard::Const as Discard,
		Fn,
		Manifest::Struct as Manifest,
		Producer::Const as Producer,
		Resources::Struct as Resources,
	},
};
use self::Struct as IPC;

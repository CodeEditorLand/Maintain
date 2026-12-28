//! # Build::Driver::Verify::IPC: IPC expectations for the harness activity check.

/// IPC expectations for the harness activity check.
#[derive(Debug, Serialize)]
pub(crate) struct Struct<'a> {

	/// DEV:IPC done names allowed to log `ok=false`.
	pub(super) AllowNoop:&'a [String],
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
		Manifest::Struct as Manifest,
		Producer::Const as Producer,
		Resources::Struct as Resources,
	},
	Runtime::Error::{Enum, Result::Type},
};

use self::Struct as IPC;

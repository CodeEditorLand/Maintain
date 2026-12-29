//! # Build::Driver::Verify::Producer: The generator address the manifest names.

/// The generator address the manifest names.
pub(crate) const Const:&str =
	"Element/Maintain/Configuration/Source/Build/Driver/Verify.rs";

use std::{collections::HashMap, fs, path::Path};

use serde::Serialize;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::{
		Driver::Verify::{
			Allow_Noop::Fn as Allow_Noop,
			Body::Struct as Body,
			Destination::Const as Destination,
			Discard::Const as Discard,
			Fn,
			IPC::Struct as IPC,
			Manifest::Struct as Manifest,
			Resources::Struct as Resources,
		},
		Resolution::Route::Table::Route_Row::Struct,
	},
};
use self::Const as Producer;

//! # Build::Driver::Verify::Discard: The generated discard vocabulary, relative to the Land root.

/// The generated discard vocabulary, relative to the Land root.
pub(crate) const Const:&str =
	crate::Codegen::Sync::Vocabulary::Discard::Constants::Destination::Const;

use std::{collections::HashMap, fs, path::Path};

use serde::Serialize;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::{
		Driver::Verify::{
			Allow_Noop::Fn as Allow_Noop,
			Body::Struct as Body,
			Destination::Const as Destination,
			Fn,
			IPC::Struct as IPC,
			Manifest::Struct as Manifest,
			Producer::Const as Producer,
			Resources::Struct as Resources,
		},
		Resolution::Route::Table::Route_Row::Struct,
	},
};
use self::Const as Discard;

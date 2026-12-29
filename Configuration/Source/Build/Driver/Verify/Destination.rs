//! # Build::Driver::Verify::Destination: The verification manifest, relative to the Land root.

/// The verification manifest, relative to the Land root.
pub(crate) const Const:&str =
	Common::Profile::Layout::TestOutput::VerifyManifestFile::Const;

use std::{collections::HashMap, fs, path::Path};

use serde::Serialize;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::{
		Driver::Verify::{
			Allow_Noop::Fn as Allow_Noop,
			Body::Struct as Body,
			Discard::Const as Discard,
			Fn,
			IPC::Struct as IPC,
			Manifest::Struct as Manifest,
			Producer::Const as Producer,
			Resources::Struct as Resources,
		},
		Resolution::Route::Table::Route_Row::Struct,
	},
};
use self::Const as Destination;

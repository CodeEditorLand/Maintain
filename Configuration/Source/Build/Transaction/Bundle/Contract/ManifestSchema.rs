//! # Build::Transaction::Bundle::Contract::ManifestSchema: The manifest schema Rest publishes.

/// The manifest schema Rest publishes.
pub const Const:&str = "land.rest.bundle.v1";

use std::{
	collections::{BTreeMap, BTreeSet, HashMap},
	path::{Component, Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::{
		Contract::Decision,
		Transaction::Bundle::{
			Contract::{
				Handoff::Struct as Handoff,
				Request::Struct as Request,
				RequestSchema::Const as REQUEST_SCHEMA,
			},
			Handoff::{
				Cache_Key::Fn as Cache_Key,
				Ensure::Fn as Ensure,
				Safe_Relative::Fn as Safe_Relative,
				Safe_URL_Path::Fn as Safe_URL_Path,
				Source_Digest::Fn as Source_Digest,
				Validate_Manifest::Fn as Validate_Manifest,
			},
		},
	},
};
use self::Const as MANIFEST_SCHEMA;

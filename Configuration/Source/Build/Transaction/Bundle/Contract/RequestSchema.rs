//! # Build::Transaction::Bundle::Contract::RequestSchema: The request schema Rest accepts.

/// The request schema Rest accepts.
pub const Const:&str = "land.rest.bundle.request.v1";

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
				ManifestSchema::Const as MANIFEST_SCHEMA,
				Request::Struct as Request,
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
use self::Const as REQUEST_SCHEMA;

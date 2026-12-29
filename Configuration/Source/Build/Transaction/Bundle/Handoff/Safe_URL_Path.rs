//! # Build::Transaction::Bundle::Handoff::Safe_URL_Path: Whether `Value` is a safe absolute URL path with no `.`/`..` segments.

/// Whether `Value` is a safe absolute URL path with no `.`/`..` segments.
pub(crate) fn Fn(Value:&str) -> bool {
	if !Value.starts_with('/') {
		return false;
	}

	Value.bytes().all(|Each| {
		Each.is_ascii_alphanumeric()
			|| matches!(Each, b'.' | b'_' | b'~' | b'-' | b'/')
	}) && Value.split('/').all(|Segment| Segment != "." && Segment != "..")
}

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
				RequestSchema::Const as REQUEST_SCHEMA,
			},
			Handoff::{
				Cache_Key::Fn as Cache_Key,
				Ensure::Fn as Ensure,
				Safe_Relative::Fn as Safe_Relative,
				Source_Digest::Fn as Source_Digest,
				Validate_Manifest::Fn as Validate_Manifest,
			},
		},
	},
};
use self::Fn as Safe_URL_Path;

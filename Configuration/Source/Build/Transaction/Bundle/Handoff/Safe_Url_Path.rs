//! # Build::Transaction::Bundle::Handoff::Safe_Url_Path: Whether `Value` is a safe absolute URL path with no `.`/`..` segments.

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
use crate::{
	Build::Contract::Decision,
	Runtime::Error::{Enum, Result::Type},
};

use self::Fn as Safe_Url_Path;
use crate::Build::Transaction::Bundle::Contract::RequestSchema::Const as REQUEST_SCHEMA;
use crate::Build::Transaction::Bundle::Contract::ManifestSchema::Const as MANIFEST_SCHEMA;
use crate::Build::Transaction::Bundle::Contract::Request::Struct as Request;
use crate::Build::Transaction::Bundle::Contract::Handoff::Struct as Handoff;
use crate::Build::Transaction::Bundle::Handoff::Ensure::Fn as Ensure;
use crate::Build::Transaction::Bundle::Handoff::Source_Digest::Fn as Source_Digest;
use crate::Build::Transaction::Bundle::Handoff::Cache_Key::Fn as Cache_Key;
use crate::Build::Transaction::Bundle::Handoff::Validate_Manifest::Fn as Validate_Manifest;
use crate::Build::Transaction::Bundle::Handoff::Safe_Relative::Fn as Safe_Relative;

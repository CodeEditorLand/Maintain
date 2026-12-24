//! # Build::Transaction::Bundle::Handoff::Safe_Relative: Whether `Relative` is a safe path below the bundle directory.

/// Whether `Relative` is a safe path below the bundle directory.
pub(crate) fn Fn(Relative:&str) -> bool {
	if Relative.is_empty()
		|| Relative.starts_with('/')
		|| Relative.starts_with('\\')
	{
		return false;
	}

	let Path = Path::new(Relative);

	if Path.is_absolute() {
		return false;
	}

	Path.components().all(|Each| matches!(Each, Component::Normal(_)))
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

use self::Fn as Safe_Relative;
use crate::Build::Transaction::Bundle::Contract::RequestSchema::Const as REQUEST_SCHEMA;
use crate::Build::Transaction::Bundle::Contract::ManifestSchema::Const as MANIFEST_SCHEMA;
use crate::Build::Transaction::Bundle::Contract::Request::Struct as Request;
use crate::Build::Transaction::Bundle::Contract::Handoff::Struct as Handoff;
use crate::Build::Transaction::Bundle::Handoff::Ensure::Fn as Ensure;
use crate::Build::Transaction::Bundle::Handoff::Source_Digest::Fn as Source_Digest;
use crate::Build::Transaction::Bundle::Handoff::Cache_Key::Fn as Cache_Key;
use crate::Build::Transaction::Bundle::Handoff::Validate_Manifest::Fn as Validate_Manifest;
use crate::Build::Transaction::Bundle::Handoff::Safe_Url_Path::Fn as Safe_Url_Path;

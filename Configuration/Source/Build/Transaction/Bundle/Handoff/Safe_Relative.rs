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
				Safe_URL_Path::Fn as Safe_URL_Path,
				Source_Digest::Fn as Source_Digest,
				Validate_Manifest::Fn as Validate_Manifest,
			},
		},
	},
};
use self::Fn as Safe_Relative;

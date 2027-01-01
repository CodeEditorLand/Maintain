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

use std::path::{
	Component,
	Path,
};

use crate::Build::{
	Transaction::Bundle::{
		Contract::{
			Handoff::ContractHandoff as Handoff,
		},
	},
};

use self::Fn as Safe_Relative;

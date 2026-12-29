//! # Knowledge::Reconcile::Projection: the projection a receipt must name for this Plan

/// The projection a receipt must name for this Plan, generation included.
///
/// # Errors
///
/// Propagates `Reader` errors when the Plan database is missing, unreadable, or
/// has the wrong scope.
pub fn Fn(LandRoot:&Path) -> Type<String> {
	let PlanPath = LandRoot.join("Target/Knowledge/Plan/IPC.redb");

	let Name = PlanPath
		.file_stem()
		.and_then(|Each| Each.to_str())
		.unwrap_or("")
		.to_string();

	Ok(format!(
		"{}#{}",
		Name,
		super::Generation::Fn(
			&Name,
			&Reader::Fn::Fn(&PlanPath, Scope::Enum::Plan)?
				.Each(OperationTable)?
		)
	))
}

use std::path::Path;

use Tabular::Storage::Table::Structure::Record::Operation::Const as OperationTable;

use ::Generator::Runtime::Error::Result::Type;
use crate::Knowledge::{Reader};
use ::Knowledge::{Scope};

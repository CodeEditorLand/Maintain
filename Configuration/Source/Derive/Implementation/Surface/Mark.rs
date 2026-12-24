//! # Derive::Implementation::Surface::Mark: Mark every row whose path or manual-tile evidence is inside an active
//!
//! ## Contract
//!
//! - `Fn`: Mark every row whose path or manual-tile evidence is inside an active
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Surface`; the parent module owns the shared contract.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::Derive::Implementation::Record::State::Row::Struct as Row;

use crate::Derive::Implementation::Record::State::Flight::Struct as Flight;

use crate::Derive::Implementation::Derive::Fn::Fn;

/// Mark every row whose path or manual-tile evidence is inside an active
/// change scope.
pub(crate) fn Fn(Rows:&mut [Row], InFlight:&[Flight]) {
	for Row in Rows {
		for Each in InFlight {
			let Hit = Each.Scope.iter().any(|Scope| {
				let Scope = Scope.trim_end_matches('/');

				if Scope == "Element" || Scope == "Documentation" {
					return false;
				}

				if Row.Path == Scope
					|| Row.Path.starts_with(&format!("{Scope}/"))
				{
					return true;
				}

				Row.Evidence.iter().any(|Each| {
					match Each.strip_prefix("ManualTile:") {
						Some(Path) => {
							Path == Scope
								|| Path.starts_with(&format!("{Scope}/"))
						},

						None => false,
					}
				})
			});

			if Hit {
				Row.InFlight = true;

				Row.Task = Each.Task.clone();

				break;
			}
		}
	}
}

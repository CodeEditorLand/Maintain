//! # Build::Driver::Verify::Allow_Noop: The discard reasons the derived vocabulary names, sorted.

/// The discard reasons the derived vocabulary names, sorted.
pub(crate) fn Fn(LandRoot:&Path) -> Type<Vec<String>> {
	let At = LandRoot.join(Discard);

	let Text = match fs::read_to_string(&At) {
		Ok(Text) => Text,

		Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => {
			return Ok(Vec::new());
		},

		Err(Cause) => return Err(Enum::IO(Cause)),
	};

	let Data:serde_json::Value =
		serde_json::from_str(&Text).map_err(|Cause| {
			Enum::Manifest(format!("{}: {Cause}", At.display()))
		})?;

	let mut Reasons:Vec<String> = Data
		.get("Reasons")
		.and_then(serde_json::Value::as_array)
		.map(|Rows| {
			Rows.iter()
				.filter_map(|Each| {
					Each.get("Reason")
						.and_then(serde_json::Value::as_str)
						.map(String::from)
				})
				.collect()
		})
		.unwrap_or_default();

	Reasons.sort();

	Reasons.dedup();

	Ok(Reasons)
}

use std::{collections::HashMap, fs, path::Path};
use serde::Serialize;
use crate::{
	Build::Resolution::Route::Table::Route_Row::Struct,
	Runtime::Error::{Enum, Result::Type},
};

use self::Fn as Allow_Noop;
use crate::Build::Driver::Verify::Destination::Const as Destination;
use crate::Build::Driver::Verify::Producer::Const as Producer;
use crate::Build::Driver::Verify::Discard::Const as Discard;
use crate::Build::Driver::Verify::Resources::Struct as Resources;
use crate::Build::Driver::Verify::Ipc::Struct as Ipc;
use crate::Build::Driver::Verify::Body::Struct as Body;
use crate::Build::Driver::Verify::Manifest::Struct as Manifest;

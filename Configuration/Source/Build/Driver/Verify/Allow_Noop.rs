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
	Build::{
		Driver::Verify::{
			Body::Struct as Body,
			Destination::Const as Destination,
			Discard::Const as Discard,
			IPC::Struct as IPC,
			Manifest::Struct as Manifest,
			Producer::Const as Producer,
			Resources::Struct as Resources,
		},
		Resolution::Route::Table::Route_Row::Struct,
	},
	Runtime::Error::{Enum, Result::Type},
};

use self::Fn as Allow_Noop;

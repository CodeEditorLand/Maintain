//! # Configuration::Profile::CLI::Inspect::Resolve::JSON: render one profile resolution as one JSON object
//!
//! ## Contract
//!
//! - `Fn(&Model::Struct) -> Result<String, String>`: serialize the resolution
//!   as one pretty-printed JSON object with the keys `Profile`, `Route`,
//!   `Description`, `Workbench`, `Environment` and `Features`. Absent optional
//!   fields serialize as `null`; the maps are sorted by key.
//!
//! ## Limits
//!
//! - Does not print or write; the caller owns the newline and the stream.
//! - Does not resolve anything; `Model::Fn` owns the values.

/// Render one resolution as one JSON object.
///
/// # Errors
///
/// Returns a message when the document cannot be serialized.
pub fn Fn(Model:&super::Model::Struct) -> Result<String, String> {
	let Document = Document {
		Profile:&Model.Name,

		Route:Model.Route.as_deref(),

		Description:Model.Description.as_deref(),

		Workbench:Model.Workbench.as_deref(),

		Environment:&Model.Environment,

		Features:&Model.Features,
	};

	serde_json::to_string_pretty(&Document)
		.map_err(|Each| format!("resolve JSON: {Each}"))
}

/// The serialized shape of one resolution.
#[derive(Serialize)]
struct Document<'a> {
	Profile:&'a str,

	Route:Option<&'a str>,

	Description:Option<&'a str>,

	Workbench:Option<&'a str>,

	Environment:&'a std::collections::BTreeMap<String, String>,

	Features:&'a std::collections::BTreeMap<String, bool>,
}

use serde::Serialize;

#[cfg(test)]
mod Tests {
	use super::*;

	/// The JSON document carries every key, sorted maps and null optionals.
	#[test]
	fn RendersOneObjectWithSortedMaps() {
		let Model = super::super::Model::Struct {
			Name:String::from("debug"),

			Route:None,

			Description:Some(String::from("Debug build")),

			Workbench:None,

			Environment:{
				let mut Map = std::collections::BTreeMap::new();

				Map.insert(String::from("Zeta"), String::from("last"));

				Map.insert(String::from("Alpha"), String::from("first"));

				Map
			},

			Environment_Declared:true,

			Features:{
				let mut Map = std::collections::BTreeMap::new();

				Map.insert(String::from("Second"), false);

				Map.insert(String::from("First"), true);

				Map
			},

			Features_Declared:true,
		};

		let Text = Fn(&Model).expect("serialize");

		let Value:serde_json::Value =
			serde_json::from_str(&Text).expect("valid JSON");

		assert_eq!(Value["Profile"], "debug");

		assert!(Value["Route"].is_null());

		assert_eq!(Value["Description"], "Debug build");

		assert!(Value["Workbench"].is_null());

		assert_eq!(Value["Environment"]["Alpha"], "first");

		assert_eq!(Value["Environment"]["Zeta"], "last");

		assert_eq!(Value["Features"]["First"].as_bool(), Some(true));

		assert_eq!(Value["Features"]["Second"].as_bool(), Some(false));

		assert!(
			Text.find("\"Alpha\"").expect("Alpha")
				< Text.find("\"Zeta\"").expect("Zeta"),
			"environment keys must be sorted: {Text}"
		);
	}
}

//! # Derive::Implementation::Parse::Vocabulary: Read `pub const <Name>: &str = "<value>"` rows into a name -> value map.
//!
//! ## Contract
//!
//! - `Fn`: Read `pub const <Name>: &str = "<value>"` rows into a name -> value map.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Parse`; the parent module owns the shared contract.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::Derive::Implementation::Derive::Fn::Fn;

/// Read `pub const <Name>: &str = "<value>"` rows into a name -> value map.
pub(crate) fn Fn(Text:&str) -> BTreeMap<String, String> {
	let mut Out:BTreeMap<String, String> = BTreeMap::new();

	let mut Rest = Text;

	while let Some(At) = Rest.find("pub const ") {
		let After = &Rest[At + "pub const ".len()..];

		let Some(Colon) = After.find(':') else {
			break;
		};

		let Name = After[..Colon].trim().to_string();

		let After = &After[Colon + 1..];

		let Some(Eq) = After.find('=') else {
			break;
		};

		let After = After[Eq + 1..].trim_start();

		if let Some(Value) = After.strip_prefix('"') {
			if let Some(End) = Value.find('"') {
				Out.insert(Name, Value[..End].to_string());

				Rest = &Value[End + 1..];

				continue;
			}
		}

		if After.is_empty() {
			break;
		}

		Rest = &After[1..];
	}

	Out
}

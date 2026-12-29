//! # Build::Transaction::Edit::JSON::DedupeJSON: Remove duplicate array entries anywhere in a JSON tree.

/// Remove duplicate array entries anywhere in a JSON tree.
pub(crate) fn Fn(Value:&mut JSONValue) -> bool {
	match Value {
		JSONValue::Array(Items) => {
			let mut Changed = false;

			for Item in Items.iter_mut() {
				match DedupeJSON(Item) {
					true => {
						Changed = true;
					},

					false => {},
				}
			}

			let mut Seen:Vec<JSONValue> = Vec::with_capacity(Items.len());

			let mut Index = 0;

			while Index < Items.len() {
				match Seen.iter().any(|Existing| Existing == &Items[Index]) {
					true => {
						Items.remove(Index);

						Changed = true;
					},

					false => {
						Seen.push(Items[Index].clone());

						Index += 1;
					},
				}
			}

			Changed
		},

		JSONValue::Object(Map) => {
			let mut Changed = false;

			for (_Key, Child) in Map.iter_mut() {
				match DedupeJSON(Child) {
					true => {
						Changed = true;
					},

					false => {},
				}
			}

			Changed
		},

		_ => false,
	}
}

use std::{fs, path::Path};

use serde::Serialize;
use serde_json::Value as JSONValue;
use Evidential::Record::Word::Enum::Enum as Word;

use crate::{
	Build::Contract::Error::Enum,
};
use ::Runtime::Report;
use self::Fn as DedupeJSON;

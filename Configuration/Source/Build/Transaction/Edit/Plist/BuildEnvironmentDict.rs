//! # Build::Transaction::Edit::Plist::BuildEnvironmentDict: Build a plist dictionary from environment variable pairs.

/// Build a plist dictionary from environment variable pairs.
pub(crate) fn Fn(
	EnvironmentVariables:&BBTreeMap<String, String>,
) -> Dictionary {
	let mut Dict = Dictionary::new();

	for (Key, Item) in EnvironmentVariables {
		Dict.insert(Key.clone(), Value::String(Item.clone()));
	}

	Dict
}

use std::{fs, path::Path};

use bbtree::unsync::BBTreeMap;
use plist::{Dictionary, Value, XmlWriteOptions};
use Evidential::Record::Word::Enum::Enum as Word;

use crate::{
	Build::{
		Contract::Error::Enum,
		Transaction::Edit::Plist::WritePlist::Fn as WritePlist,
	},
};
use ::Runtime::Report;
use self::Fn as BuildEnvironmentDict;

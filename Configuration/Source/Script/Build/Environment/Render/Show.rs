//! # Script::Build::Environment::Render::Show: Print one prefix of the resolved environment, sorted by key.

/// Print one prefix of the resolved environment, sorted by key.
pub(crate) fn Fn(Environment:&BBTreeMap<String, String>, Prefix:&str) {
	for (Key, Value) in Environment {
		if Key.starts_with(Prefix) {
			println!("{}\t{}\t{}", Prefix.to_ascii_lowercase(), Key, Value);
		}
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::Generator::Runtime::Error::{Enum, Result::Type};
use ::CodegenProduct::Product;

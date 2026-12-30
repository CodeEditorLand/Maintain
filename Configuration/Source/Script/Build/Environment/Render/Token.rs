//! # Script::Build::Environment::Render::Token: The `__Land<Section>_<Key>__` token one variable becomes.

/// The `__Land<Section>_<Key>__` token one variable becomes.
pub(crate) fn Fn(Key:&str) -> Option<String> {
	for (Source, Name) in
		[("Tier", "Tier"), ("Product", "Product"), ("Network", "Network")]
	{
		match Key.strip_prefix(Source) {
			Some(Rest) => {
				return Some(format!("__Land{}_{}__", Name, Rest));
			},

			None => {},
		}
	}

	None
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::Generator::Runtime::Error::{Enum, Result::Type};
use ::CodegenProduct::Product;

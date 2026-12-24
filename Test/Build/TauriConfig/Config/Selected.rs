//! # Test::Build::TauriConfig::Config::Selected: The selected dotted key and the Rust const name emitted for it.

use std::path::PathBuf;

/// The selected dotted key and the Rust const name emitted for it.
pub(crate) const Const:&[(&str, &str)] = &[
	("identifier", "Identifier"),
	("productName", "ProductName"),
	("version", "Version"),
	("bundle.externalBin[0]", "ExternalBinNode"),
];

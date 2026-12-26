//! # Codegen::Generator::Identity::Constants::Destination: the five product document copies
//!
//! ## Contract
//!
//! - `Const`: the five files every Element reads at run time.

/// The five files every Element reads at run time.
pub const Const:[&str; 5] = [
	"Element/Mountain/Target/release/product.json",

	"Element/Mountain/Target/debug/product.json",

	"Element/Sky/Target/product.json",

	"Target/release/product.json",

	"Target/debug/product.json",
];

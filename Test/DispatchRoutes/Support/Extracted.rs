//! # Test::DispatchRoutes::Support::Extracted: What one dispatch parse found.

/// What one dispatch parse found.
#[derive(Default)]
pub(crate) struct SupportExtracted {
	/// Every `Store::Foundation::Vocabulary::IPC::<Category>::<Name>::Const`
	/// reference, with
	/// occurrence count.
	pub(crate) Consts: BBTreeMap<String, usize>,

	/// Every exact string-literal match-arm pattern, in source order.
	pub(crate) Literals: Vec<String>,

	/// Number of `Trigger!`/`Lookup!` macro invocations read.
	pub(crate) Macros: usize,
}

use bbtree::unsync::BBTreeMap;

//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Codegen/Product.rs
//=============================================================================//
// Module: Product
//
// Brief Description: The product document as text and as parsed data.
//
// WHY THIS EXISTS:
// ================
//
// `Land/Element/Sky/Public/product.json` is the single source of truth for
// the identity every Element reads at build time and at run time. The
// generator overlays the `Product*` variables onto that document and writes
// it back, so the document must keep the text it was read from: a write
// that produced identical text must not touch the disk, and only the
// original can prove that. The parsed value is kept beside the text because
// a key this crate does not know must survive the round trip untouched.
//
// WHAT IT REFUSES:
// ================
//
// - A typed schema: the document is a generic value, so a field Land does
//   not model is still written back.
// - A lenient parse: the value is strict JSON, so a file with comments is
//   reported as unreadable instead of being rewritten into a form its
//   author never wrote.
// - An owner: the document does not know which variables overlay it,
//   because that vocabulary belongs to the generator.
//=============================================================================//

use std::path::PathBuf;

/// The product document as text and as parsed data.
#[derive(Debug, Clone)]
pub struct Product {
	/// The absolute path of the file.
	pub Path:PathBuf,

	/// The text the file held when it was read.
	pub Text:String,

	/// The parsed document, which a write replaces wholesale.
	pub Data:serde_json::Value,
}

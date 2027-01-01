//! # Codegen::Output::Eliminated::Prepare: form, stamp and validate one generated text
//!
//! ## Contract
//!
//! - `Fn(At:&Path, Text:&str, Producer:&str) -> Result<String, String>`: form,
//!   stamp and (for TypeScript extensions) tsrs-validate one generated text
//!   before it is compared or written; the write stage decodes the input bytes
//!   once and passes the borrowed text here.
//!
//! ## Limits
//!
//! - Returns a plain `String` refusal for the generation effect interpreter.

/// Form, stamp and (for TypeScript extensions) tsrs-validate one generated
/// text before it is compared or written.
pub fn Fn(At: &Path, Text: &str, Producer: &str) -> Result<String, String> {
	let Final = M!((super::Fn::Fn(At, Text, Producer)) |> Text)?;

	super::ValidateScript::Fn(At, &Final)?;

	Ok(Final)
}

use std::path::Path;

//! # Codegen::Output::Eliminated::Prepare: form, stamp and validate one generated text
//!
//! ## Contract
//!
//! - `Fn(At:&Path, Bytes:&[u8], Producer:&str) -> Result<String, String>`:
//!   form, stamp and (for TypeScript extensions) tsrs-validate one generated
//!   text before it is compared or written.
//!
//! ## Limits
//!
//! - Returns a plain `String` refusal for the generation effect interpreter.

/// Form, stamp and (for TypeScript extensions) tsrs-validate one generated
/// text before it is compared or written.
pub fn Fn(At:&Path, Bytes:&[u8], Producer:&str) -> Result<String, String> {

	let Text = String::from_utf8_lossy(Bytes);

	let Final =
		super::Fn::Fn(At, &Text, Producer).map_err(|Each| format!("{Each}"))?;

	super::ValidateScript::Fn(At, &Final)?;

	Ok(Final)
}

use std::path::Path;

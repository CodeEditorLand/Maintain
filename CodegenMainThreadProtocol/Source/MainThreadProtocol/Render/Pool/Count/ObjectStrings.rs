//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Count::ObjectStrings: count the named strings of one object field
//!
//! ## Contract
//!
//! - `Fn(Counts:&mut BBTreeMap<String,usize>, Row:&Value, Field:&str,
//!   Names:&[&str])`: count the named strings when the row field is an object.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Count`; the
//!   parent module owns the shared contract.

/// Count the named strings of one object field.
pub fn Fn(
	Counts: &mut BBTreeMap<String, usize>,

	Row: &Value,

	Field: &str,

	Names: &[&str],
) {
	if let Some(Value) = Row.get(Field).filter(|Each| Each.is_object()) {
		Count_Row_Strings(Counts, Value, Names);
	}
}

use bbtree::unsync::BBTreeMap;
use serde_json::Value;

use crate::MainThreadProtocol::Render::Pool::Count::RowStrings::Fn as Count_Row_Strings;

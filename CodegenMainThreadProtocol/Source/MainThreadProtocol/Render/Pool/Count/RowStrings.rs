//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Count::RowStrings: count the named text fields of one row
//!
//! ## Contract
//!
//! - `Fn(Counts:&mut BBTreeMap<String,usize>, Row:&Value, Names:&[&str])`:
//!   count every present string field named in `Names`.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Count`; the
//!   parent module owns the shared contract.

/// Count the named text fields of one row.
pub fn Fn(Counts: &mut BBTreeMap<String, usize>, Row: &Value, Names: &[&str]) {
	for Name in Names {
		if let Some(Text) = Row.get(*Name).and_then(Value::as_str) {
			Add_String_Count(Counts, Text);
		}
	}
}

use bbtree::unsync::BBTreeMap;
use serde_json::Value;

use crate::MainThreadProtocol::Render::Pool::Count::AddString::Fn as Add_String_Count;

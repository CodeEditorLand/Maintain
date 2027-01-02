//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Count::ArrayStrings: count the string items of one array field
//!
//! ## Contract
//!
//! - `Fn(Counts:&mut BBTreeMap<String,usize>, Row:&Value, Name:&str)`: count
//!   every string item of the named array field.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Count`; the
//!   parent module owns the shared contract.

/// Count the string items of one array field.
pub fn Fn(Counts: &mut BBTreeMap<String, usize>, Row: &Value, Name: &str) {
	if let Some(Items) = Row.get(Name).and_then(Value::as_array) {
		for Item in Items {
			if let Some(Text) = Item.as_str() {
				Add_String_Count(Counts, Text);
			}
		}
	}
}

use bbtree::unsync::BBTreeMap;
use serde_json::Value;

use crate::MainThreadProtocol::Render::Pool::Count::AddString::Fn as Add_String_Count;

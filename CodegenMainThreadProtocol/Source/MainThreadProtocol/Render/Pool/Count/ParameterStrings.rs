//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Count::ParameterStrings: count parameter name and type strings
//!
//! ## Contract
//!
//! - `Fn(Counts:&mut BBTreeMap<String,usize>, Row:&Value)`: count the `Name`
//!   and `Type` strings of every parameter in the row's `Parameters` array.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Count`; the
//!   parent module owns the shared contract.

/// Count the parameter `Name` and `Type` strings.
pub fn Fn(Counts: &mut BBTreeMap<String, usize>, Row: &Value) {
	if let Some(Parameters) = Row.get("Parameters").and_then(Value::as_array) {
		for Parameter in Parameters {
			Count_Row_Strings(Counts, Parameter, &["Name", "Type"]);
		}
	}
}

use bbtree::unsync::BBTreeMap;
use serde_json::Value;

use crate::MainThreadProtocol::Render::Pool::Count::RowStrings::Fn as Count_Row_Strings;

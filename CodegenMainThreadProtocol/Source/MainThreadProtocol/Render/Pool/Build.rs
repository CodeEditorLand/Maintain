//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Build: build the shared string, payload and guard pools
//!
//! ## Contract
//!
//! - `Fn(Derived:&Derived) -> Struct`: count every repeated string, payload and
//!   guard of the derived rows and raw method table, keep strings used more
//!   than once as indexed pool entries, and return the pool state.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool`;
//!   the parent module owns the shared contract.

/// Build the shared pools for the emitted module.
pub fn Fn(Derived: &Derived) -> Struct {
	let mut Counts: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Payloads: BBTreeMap<String, Value> = BBTreeMap::new();

	let mut Guards: BBTreeMap<String, Value> = BBTreeMap::new();

	for (_, Row) in &Derived.Rows {
		Count_Row_Strings(
			&mut Counts,
			Row,
			&[
				"Shape",
				"Method",
				"Wire",
				"Owner",
				"Reason",
				"ReturnType",
				"StockReply",
				"MountainReply",
				"EventForwarding",
				"SideEffect",
				"ObjectKey",
				"Origin",
			],
		);

		Count_Array_Strings(&mut Counts, Row, "TypeNames");

		Count_Parameter_Strings(&mut Counts, Row);

		Count_Object_Strings(
			&mut Counts,
			Row,
			"ProviderIDOwner",
			&["Key", "MintedBy", "Namespace"],
		);

		Count_Object_Strings(
			&mut Counts,
			Row,
			"Refresh",
			&["Feature", "SkyChannel", "MountainEffect"],
		);

		if let Some(Payload) = Row.get("Payload") {
			Payloads.insert(JSON_Row(Payload), Payload.clone());
		}

		if let Some(Guard) = Row.get("Guard").filter(|Each| Each.is_object()) {
			Guards.insert(JSON_Row(Guard), Guard.clone());
		}
	}

	for (Key, Row) in &Derived.Raw_Method_Table {
		Add_String_Count(&mut Counts, Key);

		Count_Row_Strings(
			&mut Counts,
			Row,
			&[
				"Owner",
				"StockReply",
				"MountainReply",
				"EventForwarding",
				"SideEffect",
				"Origin",
				"Reason",
			],
		);

		Count_Array_Strings(&mut Counts, Row, "Shapes");

		if let Some(Guard) = Row.get("Guard").filter(|Each| Each.is_object()) {
			Guards.insert(JSON_Row(Guard), Guard.clone());
		}
	}

	let Strings: Vec<String> = Counts
		.into_iter()
		.filter(|(_, Count)| *Count >= 2)
		.map(|(Text, _)| Text)
		.collect();

	let String_Index: BBTreeMap<String, usize> = Strings
		.iter()
		.enumerate()
		.map(|(Index, Text)| (Text.clone(), Index))
		.collect();

	let Payloads: Vec<Value> = Payloads.into_values().collect();

	let Payload_Index: BBTreeMap<String, usize> = Payloads
		.iter()
		.enumerate()
		.map(|(Index, Payload)| (JSON_Row(Payload), Index))
		.collect();

	let Guards: Vec<Value> = Guards.into_values().collect();

	let Guard_Index: BBTreeMap<String, usize> = Guards
		.iter()
		.enumerate()
		.map(|(Index, Guard)| (JSON_Row(Guard), Index))
		.collect();

	Struct {
		Strings,
		String_Index,
		Payloads,
		Payload_Index,
		Guards,
		Guard_Index,
	}
}

use bbtree::unsync::BBTreeMap;
use serde_json::Value;

use crate::MainThreadProtocol::{
	Derive::Output::Struct as Derived,
	Render::Pool::{
		Count::{
			AddString::Fn as Add_String_Count,
			ArrayStrings::Fn as Count_Array_Strings,
			ObjectStrings::Fn as Count_Object_Strings,
			ParameterStrings::Fn as Count_Parameter_Strings,
			RowStrings::Fn as Count_Row_Strings,
		},
		Field::JSONRow::Fn as JSON_Row,
		State::Struct,
	},
};

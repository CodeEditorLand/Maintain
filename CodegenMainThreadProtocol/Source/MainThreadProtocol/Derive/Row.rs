//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Row: build one typed MainThread protocol derived-store row
//!
//! ## Contract
//!
//! - `Fn(Key, Shape, Method, Fact, Wire, Owner, Reason, Parameters, Payload,
//!   Contract, Source_Digest) -> Store::Derived::Row::DerivedRowType`: build
//!   one typed `Store::Derived::Kind::MainThreadProtocol` row with every
//!   storable column, the derived-row provenance and the source digest.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Derive`; the
//!   parent module owns the shared contract.

/// Build one typed `Derived::MainThreadProtocol` row for a derived method.
pub fn Fn(
	Key: &str,

	Shape: &str,

	Method: &str,

	Fact: &Store::Upstream::VSCodeProtocolMethod::Type,

	Wire: &str,

	Owner: &str,

	Reason: &str,

	Parameters: &[Value],

	Payload: &Value,

	Contract: &Value,

	Source_Digest: &str,
) -> Store::Derived::Row::DerivedRowType {
	let ParameterShape: Vec<String> = Parameters
		.iter()
		.map(|Parameter| {
			Parameter_Text(
				&Str(Parameter, "Name"),
				&Str(Parameter, "Type"),
				Parameter
					.get("Optional")
					.and_then(Value::as_bool)
					.unwrap_or(false),
				Parameter.get("Rest").and_then(Value::as_bool).unwrap_or(false),
			)
		})
		.collect();

	let ReturnType = Fact.Return.as_str();

	let ReturnOptionalThenable = Fact.ReturnOptionalThenable;

	let Channel = Fact.Channel.as_str();

	let Channels = if Channel.is_empty() {
		vec![Shape.to_string()]
	} else {
		vec![Channel.to_string()]
	};

	Store::Derived::Row::DerivedRowType {
		Kind: Store::Derived::Kind::DerivedKindEnum::MainThreadProtocol,

		Key: Key.to_string(),

		Values: vec![
			Column(
				"Direction",
				Store::Derived::Value::DerivedValueEnum::Text(
					Direction.to_string(),
				),
			),
			Column(
				"Request",
				Store::Derived::Value::DerivedValueEnum::Text(Wire.to_string()),
			),
			Column(
				"Response",
				Store::Derived::Value::DerivedValueEnum::Text(
					ReturnType.to_string(),
				),
			),
			Column(
				"ParameterShape",
				Store::Derived::Value::DerivedValueEnum::TextList(
					ParameterShape,
				),
			),
			Column(
				"Owner",
				Store::Derived::Value::DerivedValueEnum::Text(
					Owner.to_string(),
				),
			),
			Column(
				"Policy",
				Store::Derived::Value::DerivedValueEnum::Text(
					Reason.to_string(),
				),
			),
			Column(
				"Async",
				Store::Derived::Value::DerivedValueEnum::Flag(Is_Async(
					ReturnType,
					ReturnOptionalThenable,
				)),
			),
			Column(
				"Channels",
				Store::Derived::Value::DerivedValueEnum::TextList(Channels),
			),
			Column(
				"Shape",
				Store::Derived::Value::DerivedValueEnum::Text(
					Shape.to_string(),
				),
			),
			Column(
				"Method",
				Store::Derived::Value::DerivedValueEnum::Text(
					Method.to_string(),
				),
			),
			Column(
				"Wire",
				Store::Derived::Value::DerivedValueEnum::Text(Wire.to_string()),
			),
			Column(
				"TypeNames",
				Store::Derived::Value::DerivedValueEnum::TextList(
					Fact.ParamTypes.clone(),
				),
			),
			Column(
				"ReturnVoid",
				Store::Derived::Value::DerivedValueEnum::Flag(Fact.ReturnVoid),
			),
			Column(
				"Event",
				Store::Derived::Value::DerivedValueEnum::Flag(Fact.Event),
			),
			Column(
				"Register",
				Store::Derived::Value::DerivedValueEnum::Flag(Fact.Register),
			),
			Column(
				"Payload",
				Store::Derived::Value::DerivedValueEnum::Text(Payload_Text(
					Payload,
				)),
			),
			Column(
				"RawRelay",
				Store::Derived::Value::DerivedValueEnum::Flag(
					Contract
						.get("RawRelay")
						.and_then(Value::as_bool)
						.unwrap_or(false),
				),
			),
			Column(
				"MountainForward",
				Store::Derived::Value::DerivedValueEnum::Flag(
					Contract
						.get("MountainForward")
						.and_then(Value::as_bool)
						.unwrap_or(false),
				),
			),
			Column(
				"StockReply",
				Store::Derived::Value::DerivedValueEnum::Text(Str(
					Contract,
					"StockReply",
				)),
			),
			Column(
				"MountainReply",
				Store::Derived::Value::DerivedValueEnum::Text(Str(
					Contract,
					"MountainReply",
				)),
			),
			Column(
				"RequiresReplyRouting",
				Store::Derived::Value::DerivedValueEnum::Flag(
					Contract
						.get("RequiresReplyRouting")
						.and_then(Value::as_bool)
						.unwrap_or(false),
				),
			),
			Column(
				"EventForwarding",
				Store::Derived::Value::DerivedValueEnum::Text(Str(
					Contract,
					"EventForwarding",
				)),
			),
			Column(
				"Refresh",
				Store::Derived::Value::DerivedValueEnum::Text(Refresh_Text(
					Contract.get("Refresh"),
				)),
			),
			Column(
				"SideEffect",
				Store::Derived::Value::DerivedValueEnum::Text(Str(
					Contract,
					"SideEffect",
				)),
			),
			Column(
				"ProviderIDOwner",
				Store::Derived::Value::DerivedValueEnum::Text(Provider_Text(
					Contract.get("ProviderIDOwner"),
				)),
			),
			Column(
				"ObjectKey",
				Store::Derived::Value::DerivedValueEnum::Text(Str(
					Contract,
					"ObjectKey",
				)),
			),
			Column(
				"Guard",
				Store::Derived::Value::DerivedValueEnum::Text(Guard_Text(
					Contract.get("Guard"),
				)),
			),
			Column(
				"Origin",
				Store::Derived::Value::DerivedValueEnum::Text(Str(
					Contract, "Origin",
				)),
			),
		],

		Provenance: Provenance.to_string(),

		Source_Digest: Source_Digest.to_string(),
	}
}

use serde_json::Value;

use crate::MainThreadProtocol::{
	Constants::{
		Direction::Const as Direction,
		Provenance::Const as Provenance,
	},
	Derive::{
		Field::{Column::Fn as Column, Str::Fn as Str},
		Text::{
			Async::Fn as Is_Async,
			Guard::Fn as Guard_Text,
			Parameter::Fn as Parameter_Text,
			Payload::Fn as Payload_Text,
			Provider::Fn as Provider_Text,
			Refresh::Fn as Refresh_Text,
		},
	},
};

//! # CodegenMainThreadProtocol::MainThreadProtocol::Tests::Derive::RowValidates: a derived row validates and round-trips through the derived-store codec

/// A derived row validates and round-trips through the derived-store codec
#[test]
fn Derived_Row_Validates_And_Round_Trips_Through_Codec() {
	let Fact = SampleFact::Fn();

	let Parameters = Params(&Fact);

	let Contract = json!({
		"EventForwarding": "None",
		"Guard": {"Condition": "NativeExtensionHostRPC", "YieldTo": "Stock"},
		"MountainForward": false,
		"MountainReply": "None",
		"ObjectKey": "sample",
		"Origin": "ExtHost",
		"ProviderIDOwner": null,
		"RawRelay": true,
		"Refresh": null,
		"RequiresReplyRouting": true,
		"SideEffect": "None",
		"StockReply": "AwaitRenderer",
	});

	let Row = Derived_Row(
		"MainThreadSampleShape/$sample",
		"MainThreadSampleShape",
		"$sample",
		&Fact,
		"sample",
		"StockRenderer",
		"stock renderer owns the method; renderer-reply-only wait required",
		&Parameters,
		&json!({"Fields": {"Count": 1}, "Kind": "Object"}),
		&Contract,
		"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
	);

	Row.Validate().expect("valid MainThreadProtocol row");

	assert_eq!(
		Row.Kind,
		Store::Derived::Kind::DerivedKindEnum::MainThreadProtocol
	);

	assert_eq!(Row.Key, "MainThreadSampleShape/$sample");

	assert_eq!(Row.Provenance, "Maintain.Codegen.MainThreadProtocol");

	let Column = |Name: &str| {
		Row.Values
			.iter()
			.find(|Each| Each.Name == Name)
			.map(|Each| Each.Value.clone())
	};

	assert_eq!(
		Column("Direction"),
		Some(Store::Derived::Value::DerivedValueEnum::Text(
			"ExtHostToMainThread".into()
		))
	);

	assert_eq!(
		Column("Request"),
		Some(Store::Derived::Value::DerivedValueEnum::Text(
			"sample".into()
		))
	);

	assert_eq!(
		Column("Response"),
		Some(Store::Derived::Value::DerivedValueEnum::Text(
			"Promise<number>".into()
		))
	);

	assert_eq!(
		Column("ParameterShape"),
		Some(Store::Derived::Value::DerivedValueEnum::TextList(vec![
			"...values:string[]".into(),
			"count:number?".into(),
		]))
	);

	assert_eq!(
		Column("Owner"),
		Some(Store::Derived::Value::DerivedValueEnum::Text(
			"StockRenderer".into()
		))
	);

	assert_eq!(
		Column("Async"),
		Some(Store::Derived::Value::DerivedValueEnum::Flag(true))
	);

	assert_eq!(
		Column("Channels"),
		Some(Store::Derived::Value::DerivedValueEnum::TextList(vec![
			"MainThreadSample".into()
		]))
	);

	assert_eq!(
		Column("Payload"),
		Some(Store::Derived::Value::DerivedValueEnum::Text(
			"Object:Count=1".into()
		))
	);

	assert_eq!(
		Column("RawRelay"),
		Some(Store::Derived::Value::DerivedValueEnum::Flag(true))
	);

	assert_eq!(
		Column("MountainForward"),
		Some(Store::Derived::Value::DerivedValueEnum::Flag(false))
	);

	assert_eq!(
		Column("StockReply"),
		Some(Store::Derived::Value::DerivedValueEnum::Text(
			"AwaitRenderer".into()
		))
	);

	assert_eq!(
		Column("MountainReply"),
		Some(Store::Derived::Value::DerivedValueEnum::Text("None".into()))
	);

	assert_eq!(
		Column("RequiresReplyRouting"),
		Some(Store::Derived::Value::DerivedValueEnum::Flag(true))
	);

	assert_eq!(
		Column("Guard"),
		Some(Store::Derived::Value::DerivedValueEnum::Text(
			"NativeExtensionHostRPC|Stock".into()
		))
	);

	let Bytes = Store::Derived::Codec::Encode(&Row).expect("encode row");

	assert_eq!(
		Store::Derived::Codec::Decode(&Bytes).expect("decode row"),
		Row
	);
}

use serde_json::json;

use crate::MainThreadProtocol::{
	Derive::Field::Params::Fn as Params,
	Derive::Row::Fn as Derived_Row,
	Tests::Support::SampleFact,
};

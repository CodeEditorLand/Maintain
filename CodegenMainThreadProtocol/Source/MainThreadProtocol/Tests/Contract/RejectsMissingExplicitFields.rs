//! # CodegenMainThreadProtocol::MainThreadProtocol::Tests::Contract::RejectsMissingExplicitFields: a contract row missing explicit fields is refused with the ownership, guard, reply and object-key errors

/// A contract row missing explicit fields is refused with the ownership, guard, reply and object-key errors
#[test]
fn Contract_Rejects_Missing_Explicit_Contract_Fields() {
	let mut Errors = Vec::new();

	Validate_Contract(
		"MainThreadSampleShape/$sample",
		&json!({
			"Event": false,
			"Method": "$sample",
			"Owner": "StockRenderer",
			"ReturnType": "void",
		}),
		&mut Errors,
	);

	assert!(Errors.iter().any(|Each| {
		Each.contains("RawRelay must be true iff Owner is not Mountain")
	}));

	assert!(Errors.iter().any(|Each| {
		Each.contains("Owner StockRenderer requires a generated Guard")
	}));

	assert!(Errors.iter().any(|Each| Each.contains("invalid StockReply")));

	assert!(
		Errors
			.iter()
			.any(|Each| Each.contains("ObjectKey must be non-empty"))
	);
}

use serde_json::json;

use crate::MainThreadProtocol::Contract::Validate::Fn as Validate_Contract;

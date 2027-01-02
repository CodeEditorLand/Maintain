//! # CodegenMainThreadProtocol::MainThreadProtocol::Tests::Derive::Text::ParameterShape: parameter shapes flatten the optional and rest markers

/// Parameter shapes flatten the optional and rest markers
#[test]
fn Parameter_Shape_Flattens_Optional_And_Rest() {
	assert_eq!(
		Parameter_Text("values", "string[]", false, true),
		"...values:string[]"
	);

	assert_eq!(
		Parameter_Text("count", "number", true, false),
		"count:number?"
	);
}

use crate::MainThreadProtocol::Derive::Text::Parameter::Fn as Parameter_Text;

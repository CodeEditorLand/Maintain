//! # CodegenMainThreadProtocol::MainThreadProtocol::Tests::Render::DerivesParameterShapes: the emitted module derives parameter shapes and payloads at load from the method rows and legacy aliases

/// The emitted module derives parameter shapes and payloads at load from the
/// method rows and legacy aliases
#[test]
fn Emitted_Module_Derives_Parameter_Shapes_And_Payloads_At_Load() {
	let Own = ModuleSource::Const;

	assert!(Own.contains(concat!(
		"const MainThreadLegacyPayloadAliases: Readonly<Record<string, string>> = {}",
		";"
	)));

	assert!(
		Own.contains(concat!(
			"Object.fromEntries(MainThreadPayload",
			"Entries)"
		))
	);

	assert!(Own.contains(concat!(
		"legacy payload alias {AliasOf} does not match the aliased ",
		"MainThreadMethodRow payload"
	)));

	assert!(!Own.contains(concat!("ParameterShapes", ".into_iter()")));

	assert!(!Own.contains(concat!("PayloadByMethod", ".into_iter()")));

	assert!(Own.contains(concat!(
		"const MainThreadMethodRowValues: readonly MainThreadMethodRowValues[] = ["
	)));

	assert!(Own.contains(concat!(
		"const DecodeMainThreadMethodRow = (Values: MainThreadMethodRowValues)"
	)));

	assert!(Own.contains(concat!(
		"const DecodeMainThreadRawMethodContract = (Values: MainThreadRawMethodContractValues)"
	)));
}

use crate::MainThreadProtocol::Tests::Support::ModuleSource;

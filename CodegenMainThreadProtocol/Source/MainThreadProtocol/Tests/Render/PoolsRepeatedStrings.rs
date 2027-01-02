//! # CodegenMainThreadProtocol::MainThreadProtocol::Tests::Render::PoolsRepeatedStrings: the emitted module pools repeated strings, payloads and guards and decodes fresh row objects

/// The emitted module pools repeated strings, payloads and guards and decodes
/// fresh row objects
#[test]
fn Emitted_Module_Pools_Repeated_Strings_Payloads_And_Guards() {
	let Own = ModuleSource::Const;

	assert!(Own.contains("type MainThreadPooledString = string | number;"));

	assert!(
		Own.contains(
			"const MainThreadProtocolStringPool: readonly string[] = ["
		)
	);

	assert!(Own.contains(
		"const MainThreadProtocolPayloadPool: readonly MainThreadPayloadMapping[] = ["
	));

	assert!(Own.contains(
		"const MainThreadProtocolGuardPool: readonly MainThreadGuard[] = ["
	));

	assert!(Own.contains("const DecodeMainThreadProtocolString = (Value: MainThreadPooledString): string =>"));

	assert!(Own.contains(
		"const DecodeMainThreadPayload = (Value: number): MainThreadPayloadMapping =>"
	));

	assert!(Own.contains("const DecodeMainThreadGuard = (Value: number | null): MainThreadGuard | null =>"));

	assert!(Own.contains("\\tPayload: number,"));

	assert!(Own.contains("\\tGuard: number | null,"));

	assert!(Own.contains("\\tShape: MainThreadPooledString,"));

	assert!(Own.contains("Payload: DecodeMainThreadPayload(PayloadIndex),"));

	assert!(Own.contains("Guard: DecodeMainThreadGuard(Guard),"));
}

use crate::MainThreadProtocol::Tests::Support::ModuleSource;

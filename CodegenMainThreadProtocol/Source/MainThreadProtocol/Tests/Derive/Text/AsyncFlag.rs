//! # CodegenMainThreadProtocol::MainThreadProtocol::Tests::Derive::Text::AsyncFlag: the async flag tracks Promise, Thenable and an optional thenable

/// The async flag tracks Promise, Thenable and an optional thenable
#[test]
fn Async_Flag_Tracks_Promise_Thenable_And_Optional_Thenable() {
	assert!(Is_Async("Promise<number>", false));

	assert!(Is_Async("Thenable<string>", false));

	assert!(Is_Async("number", true));

	assert!(!Is_Async("void", false));
}

use crate::MainThreadProtocol::Derive::Text::Async::Fn as Is_Async;

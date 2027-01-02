//! # CodegenMainThreadProtocol::MainThreadProtocol::Tests::Fn::GeneratorPublishesRows: the generator publishes typed rows at the emit boundary and emits no JSON artifact

/// The generator publishes typed rows at the emit boundary and emits no JSON
/// artifact
#[test]
fn Generator_Publishes_Rows_To_Store_At_Emit_Boundary() {
	let Own = ModuleSource::Const;

	assert!(
		Own.contains(concat!(
			"Store::Derived::Publish::Fn(",
			"StorePath, Rows)"
		))
	);

	assert!(Own.contains(concat!(
		"Kind: Store::Derived::Kind::DerivedKindEnum::",
		"MainThreadProtocol"
	)));

	assert!(Own.contains(concat!("if ", "!DryRun {")));

	assert!(!Own.contains(concat!("MainThreadProtocol", ".json")));
}

use crate::MainThreadProtocol::Tests::Support::ModuleSource;

//! # CodegenMainThreadProtocol::MainThreadProtocol::Tests::Render::CarriesShapeRows: the emitted module carries the shape rows and the protocol digest

/// The emitted module carries the shape rows and the protocol digest
#[test]
fn Emitted_Module_Carries_Shape_Rows_And_Protocol_Digest() {
	let Own = ModuleSource::Const;

	assert!(Own.contains("export interface MainThreadShapeRow {"));

	assert!(Own.contains(
		"export const MainThreadShapeRows: Readonly<Record<string, MainThreadShapeRow>> = {};"
	));

	assert!(
		Own.contains("export const MainThreadProtocolDigest: string = {};")
	);

	assert!(Own.contains("\"ShapeRowCount\": Shape_Rows.len(),"));
}

use crate::MainThreadProtocol::Tests::Support::ModuleSource;

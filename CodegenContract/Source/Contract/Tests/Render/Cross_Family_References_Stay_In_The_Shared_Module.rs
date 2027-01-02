//! # Contract::Tests::Render::Cross_Family_References_Stay_In_The_Shared_Module: cross-family referenced DTO types render only into the shared module

/// Cross-family referenced DTO types render only into the shared module.
#[test]
fn Cross_Family_References_Stay_In_The_Shared_Module() {
	let Shared_Field = Field {
		Name: String::from("id"),

		Type: Primitive::Fn("string"),

		Optional: false,

		Nullable: false,

		Alias: Vec::new(),

		Doc: String::new(),
	};

	let Output = Output {
		Schema: String::from(Output_Schema),

		Source_Digest: "0".repeat(64),

		Types: vec![
			Type_Def {
				Name: String::from("SharedDTO"),

				Contract: String::from("Alpha"),

				Kind: String::from("struct"),

				Doc: String::new(),

				Pins: Vec::new(),

				Fields: vec![Shared_Field],

				Items: Vec::new(),
			},
			Type_Def {
				Name: String::from("ConsumerDTO"),

				Contract: String::from("Beta"),

				Kind: String::from("struct"),

				Doc: String::new(),

				Pins: Vec::new(),

				Fields: vec![Field {
					Name: String::from("shared"),

					Type: Type_Expr::Ref { Ref: String::from("SharedDTO") },

					Optional: false,

					Nullable: false,

					Alias: Vec::new(),

					Doc: String::new(),
				}],

				Items: Vec::new(),
			},
		],

		TypeScript_Path: String::from(Render::TypeScript_Path::Const),

		Rust_Path: String::from(Render::Rust_Path::Const),

		Checks: Vec::new(),

		Problems: Vec::new(),
	};

	let Shared = Render::Shared_Names::Fn(&Output);

	assert!(Shared.contains("SharedDTO"));

	assert!(!Shared.contains("ConsumerDTO"));

	let Shared_Module = Render::TypeScript_Shared::Fn(&Output);

	assert!(Shared_Module.contains("export interface SharedDTO"));

	assert!(Shared_Module.contains("export const SharedDTOCodec"));

	assert!(Shared_Module.contains("from \"./CodecRuntime.js\";"));

	assert!(
		Shared_Module
			.contains("Define_Container_Codec<SharedDTOKind>(\"SharedDTO\", [")
	);

	assert!(
		Shared_Module
			.contains("export type SharedDTO = Container<SharedDTOKind>;")
	);

	assert!(
		Shared_Module
			.contains("@codeeditorland/common/Target/Function/Container.js")
	);

	assert!(!Shared_Module.contains("const Wire"));

	assert!(!Shared_Module.contains("export interface ConsumerDTO"));

	let Alpha = Render::TypeScript_Family::Fn(&Output, "Alpha");

	assert!(!Alpha.contains("export interface SharedDTO"));

	assert!(!Alpha.contains("export const SharedDTOCodec"));

	let Beta = Render::TypeScript_Family::Fn(&Output, "Beta");

	assert!(Beta.contains("export interface ConsumerDTO"));

	assert!(Beta.contains("SharedDTOCodec,"));

	assert!(Beta.contains("type SharedDTO,"));

	assert!(Beta.contains("() => SharedDTOCodec"));

	assert!(Beta.contains("from \"./CodecRuntime.js\";"));

	assert!(!Beta.contains("Function/Boundary.js"));

	assert!(Beta.contains("from \"./Shared.js\";"));

	assert!(!Beta.contains("export interface SharedDTO"));
}

use crate::Contract::{
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
	Render,
	Tests::Support::Primitive,
};

//! # Contract::Tests::Support::Sample_Types: the four sample schema types used by the pin tests

/// The four sample schema types used by the pin tests.
pub(crate) fn Fn() -> Vec<Type_Def> {
	vec![
		Type_Def {
			Name: String::from("SampleDTO"),

			Contract: String::from("Sample"),

			Kind: String::from("struct"),

			Doc: String::new(),

			Pins: vec![Pin_Kind::Fn(
				"upstream-type",
				"Upstream.ts",
				"SampleDTO",
				"",
			)],

			Fields: vec![
				Field {
					Name: String::from("id"),

					Type: Primitive::Fn("string"),

					Optional: false,

					Nullable: false,

					Alias: Vec::new(),

					Doc: String::new(),
				},
				Field {
					Name: String::from("count"),

					Type: Primitive::Fn("number"),

					Optional: true,

					Nullable: false,

					Alias: Vec::new(),

					Doc: String::new(),
				},
			],

			Items: Vec::new(),
		},
		Type_Def {
			Name: String::from("SampleTuple"),

			Contract: String::from("Sample"),

			Kind: String::from("tuple"),

			Doc: String::new(),

			Pins: vec![Pin_Kind::Fn(
				"upstream-tuple",
				"Upstream.ts",
				"SampleTuple",
				"",
			)],

			Fields: Vec::new(),

			Items: vec![
				Field {
					Name: String::from("handle"),

					Type: Primitive::Fn("number"),

					Optional: false,

					Nullable: false,

					Alias: Vec::new(),

					Doc: String::new(),
				},
				Field {
					Name: String::from("items"),

					Type: Type_Expr::Array {
						Array: Box::new(Type_Expr::Ref {
							Ref: String::from("SampleDTO"),
						}),
					},

					Optional: false,

					Nullable: false,

					Alias: Vec::new(),

					Doc: String::new(),
				},
			],
		},
		Type_Def {
			Name: String::from("SamplePayload"),

			Contract: String::from("Sample"),

			Kind: String::from("struct"),

			Doc: String::new(),

			Pins: vec![Pin_Kind::Fn(
				"emit-keys",
				"Mountain.rs",
				"",
				"\"sample/event\",",
			)],

			Fields: vec![
				Field {
					Name: String::from("id"),

					Type: Primitive::Fn("string"),

					Optional: false,

					Nullable: false,

					Alias: Vec::new(),

					Doc: String::new(),
				},
				Field {
					Name: String::from("count"),

					Type: Primitive::Fn("number"),

					Optional: true,

					Nullable: false,

					Alias: Vec::new(),

					Doc: String::new(),
				},
			],

			Items: Vec::new(),
		},
		Type_Def {
			Name: String::from("SampleStorageDTO"),

			Contract: String::from("Sample"),

			Kind: String::from("struct"),

			Doc: String::new(),

			Pins: vec![Pin_Kind::Fn("rust-dto", "StorageDTO.rs", "", "")],

			Fields: vec![
				Field {
					Name: String::from("key"),

					Type: Primitive::Fn("string"),

					Optional: false,

					Nullable: false,

					Alias: Vec::new(),

					Doc: String::new(),
				},
				Field {
					Name: String::from("value"),

					Type: Primitive::Fn("json"),

					Optional: true,

					Nullable: false,

					Alias: Vec::new(),

					Doc: String::new(),
				},
			],

			Items: Vec::new(),
		},
	]
}

use crate::Contract::{
	Model::{Field, Type_Def, Type_Expr},
	Tests::Support::{Pin_Kind, Primitive},
};

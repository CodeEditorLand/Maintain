//! # Format::Rule::Keys::Transform: Sort the keys of one Rust source.
//!
//! ## Contract
//!
//! - `Fn`: Sort the keys of one Rust source.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Keys`; the parent module owns the shared
//!   contract.

/// Sort the keys of one Rust source.
pub fn Fn(Source:&str, _Path:&Path) -> String {

	let Parsed = match syn::parse_file(Source) {
		Ok(Each) => Each,

		Err(_) => return Source.to_string(),
	};

	let mut Collector = crate::Format::Rule::Keys::Collector::Struct {
		Containers:Vec::new(),

		Source,
	};

	syn::visit::Visit::visit_file(&mut Collector, &Parsed);

	let Comments = crate::Format::Rule::Keys::Rust_Comments::Fn(Source);

	Style::Keys::Sort::Fn(Source, &Comments, Collector.Containers)
}

#[cfg(test)]
mod Tests {
	/// Sort the keys of a Rust source with a `.rs` test path.
	fn Rust(Source:&str) -> String { Fn(Source, Path::new("Test.rs")) }

	/// A flat `json!` object is sorted by key.
	#[test]
	fn SortsJSONKeys() {
		assert_eq!(
			Rust(
				"fn f() {\n\tlet X = json!({\n\t\t\"b\": 1,\n\t\t\"a\": \
		              2\n\t});\n}\n"
			),

			"fn f() {\n\tlet X = json!({\n\t\t\"a\": \
		                2,\n\t\t\"b\": 1\n\t});\n}\n"
		);
	}

	/// A nested `json!` object is sorted at both levels.
	#[test]
	fn SortsNestedJSONKeys() {
		assert_eq!(
			Rust(
				"fn f() { let X = json!({ \"b\": { \"y\": 1, \"x\": 2 }, \
		              \"a\": 3 }); }\n"
			),

			"fn f() { let X = json!({ \"a\": 3, \"b\": { \"x\": 2, \
		                \"y\": 1 } }); }\n"
		);
	}

	/// A Rust struct literal keeps its source order.
	#[test]
	fn KeepsStructLiteralOrder() {
		// Field order in a Rust struct literal is evaluation order: never sort
		// it.
		let Source = "fn f() { let X = Opts { Z:1, A:2, M:3 }; }\n";

		assert_eq!(Rust(Source), Source);
	}

	/// A `serde_json::json!` object with nested objects and arrays sorts at
	/// every level.
	#[test]
	fn SortsTheUserExample() {
		assert_eq!(
			Rust(
				"fn f() {\n\tlet Tsconfig = serde_json::json!({\n\t\t\"extends\": \
			 EditorAbs.join(\"src\").join(\"tsconfig.json\").\
			 to_string_lossy(),\n\t\t\"exclude\": [\"**/test/**\", \
			 \"**/*.test.ts\"],\n\t\t\"compilerOptions\": {\n\t\t\t\"types\": \
			 Types,\n\t\t\t\"typeRoots\": [\"./node_modules/@types\", \
			 \"./node_modules\"],\n\t\t\t\"rootDir\": \
			 EditorAbs.join(\"src\").to_string_lossy(),\n\t\t\t\"noEmit\": \
			 true\n\t\t}\n\t});\n}\n"
			),

			"fn f() {\n\tlet Tsconfig = \
		                serde_json::json!({\n\t\t\"compilerOptions\": \
		                {\n\t\t\t\"noEmit\": true,\n\t\t\t\"rootDir\": \
		                EditorAbs.join(\"src\").to_string_lossy(),\n\t\t\t\"\
typeRoots\": [\"./node_modules/@types\", \"./node_modules\"],\n\t\t\t\"types\": Types\n\t\t},\n\t\t\"exclude\": [\"**/test/**\", \"**/*.test.ts\"],\n\t\t\"extends\": EditorAbs.join(\"src\").join(\"tsconfig.json\").to_string_lossy()\n\t});\n}\n"
		);
	}

	use super::*;
}

use std::{fs, path::Path};

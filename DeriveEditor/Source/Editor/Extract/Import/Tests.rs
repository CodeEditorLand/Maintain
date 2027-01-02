//! # DeriveEditor::Editor::Extract::Import::Tests: every import form is reported with its binding kind

use super::*;
use crate::Editor::Extract::Import::{
	Binding::ImportBinding as BindingRecord,
	Kind::ImportKindEnum as BindingKind,
	Reexport::ImportReexport as ReexportRecord,
};

/// Every import form is reported with its binding kind.
#[test]
fn ReadsNamedDefaultAndNamespaceBindings() {
	assert_eq!(
		ReadBindings::Fn(
			r#"
		import { Position } from './position.js';
		import Default from './default.js';
		import * as Namespace from './namespace.js';
		import { A as B } from 'vs/base/common/a.js';
	"#,
			"src/a.ts"
		)
		.expect("parses"),
		vec![
			BindingRecord {
				From: "./position.js".to_string(),

				Name: "Position".to_string(),

				Kind: BindingKind::Named,
			},
			BindingRecord {
				From: "./default.js".to_string(),

				Name: "Default".to_string(),

				Kind: BindingKind::Default,
			},
			BindingRecord {
				From: "./namespace.js".to_string(),

				Name: "Namespace".to_string(),

				Kind: BindingKind::Namespace,
			},
			BindingRecord {
				From: "vs/base/common/a.js".to_string(),

				Name: "A".to_string(),

				Kind: BindingKind::Named,
			},
		]
	);
}

/// Declared, local-exported, default and re-exported types are all reported.
#[test]
fn ReadsDeclaredDefaultAndReexportedTypes() {
	let Exports = ReadExports::Fn(
		r#"
		export class Direct {}
		export enum Mode { A = 0 }
		class Local {}
		export { Local };
		export default class Named {}
		export { A, B as C } from './other.js';
		export * from './star.js';
	"#,
		"src/a.ts",
	)
	.expect("parses");

	assert_eq!(
		Exports.Class,
		vec!["Direct".to_string(), "Mode".to_string(), "Local".to_string()]
	);

	assert_eq!(Exports.Default, Some("Named".to_string()));

	assert_eq!(
		Exports.Named,
		vec![
			ReexportRecord {
				Exported: "A".to_string(),

				Local: "A".to_string(),

				From: Some("./other.js".to_string()),
			},
			ReexportRecord {
				Exported: "C".to_string(),

				Local: "B".to_string(),

				From: Some("./other.js".to_string()),
			},
		]
	);

	assert_eq!(Exports.All, vec!["./star.js".to_string()]);
}

/// An out-of-line default export names a locally declared class.
#[test]
fn ReadsOutOfLineDefaultIdentifier() {
	let Exports =
		ReadExports::Fn("class Local {}\nexport default Local;\n", "src/a.ts")
			.expect("parses");

	assert_eq!(Exports.Default, Some("Local".to_string()));

	assert!(Exports.Class.is_empty());
}

/// A default export of a value names no projectable type.
#[test]
fn IgnoresNonTypeDefaultExport() {
	assert_eq!(
		ReadExports::Fn(
			"const Value = { A: 1 };\nexport default Value;\n",
			"src/a.ts"
		)
		.expect("parses")
		.Default,
		None
	);
}

/// Namespace members are read in both value and type positions, sorted.
#[test]
fn ReadsNamespaceMembersInValueAndTypePositions() {
	let Text = r#"
		import * as ns from './m.js';
		class Uses {
			field: ns.Thing;
			method() { return ns.Other; }
		}
	"#;

	assert_eq!(
		Usage::Fn(Text, "src/a.ts", "ns").expect("parses"),
		vec!["Other".to_string(), "Thing".to_string()]
	);

	assert!(Usage::Fn(Text, "src/a.ts", "other").expect("parses").is_empty());
}

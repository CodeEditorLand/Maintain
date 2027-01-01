//! # Template::TsconfigCheck::Models: the decision table keyed by Element directory name

/// The decision table keyed by Element directory name.
pub(in crate::TsconfigCheck) fn Fn() -> Vec<(&'static str, Model)> {
	vec![
		(
			"Cocoon",
			Model {
				RootDir: ".",

				Include: &["Source"],

				Declaration: Some(false),

				EmitDeclarationOnly: Some(false),

				Types: Some(&["node"]),

				TypeRoots: None,
			},
		),
		(
			"Common",
			Model {
				RootDir: ".",

				Include: &["TypeScript"],

				Declaration: Some(false),

				EmitDeclarationOnly: Some(false),

				Types: None,

				TypeRoots: None,
			},
		),
		(
			"Sky",
			Model {
				RootDir: ".",

				Include: &["Source", "Configuration/Override"],

				Declaration: None,

				EmitDeclarationOnly: None,

				Types: None,

				TypeRoots: Some(&[
					"./node_modules/@types",
					"./node_modules",
					"../../node_modules/@types",
					"../../node_modules",
				]),
			},
		),
		(
			"Wind",
			Model {
				RootDir: "..",

				Include: &[
					"Source",
					"Configuration/Generated",
					"Configuration/Override",
				],

				Declaration: None,

				EmitDeclarationOnly: Some(false),

				Types: None,

				TypeRoots: None,
			},
		),
		(
			"Worker",
			Model {
				RootDir: ".",

				Include: &["Source"],

				Declaration: Some(false),

				EmitDeclarationOnly: Some(false),

				Types: None,

				TypeRoots: None,
			},
		),
	]
}

use super::Model::TsconfigCheckModelRow as Model;

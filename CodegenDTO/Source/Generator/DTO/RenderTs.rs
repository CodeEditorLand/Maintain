//! # CodegenDTO::Generator::DTO::RenderTs: render one family as a TypeScript declaration module
//!
//! ## Contract
//!
//! - `Fn(Family:&Family_Model) -> Type<String>`: render one Common DTO family
//!   as a TypeScript declaration module through the render-only TypeScript
//!   machine (`Syntactic::TypeScript::Machine::Entry::Render_Module::Fn`),
//!   which parses with OXC, applies the typed `Model::Type_Decl` and
//!   `Model::Import_Decl` rows to the OXC AST and renders with `oxc_codegen`;
//!   the shared write stage or `Eliminated::Fn` gates the emitted `.ts` once at
//!   its real path.
//! - `MUST` build every Sky declaration as typed model rows: record structs
//!   become the canonical Container row triple (`<Name>Body` interface,
//!   `<Name>Kind extends Kind` interface with Body/Name/Facets slots and
//!   `<Name> = Container<<Name>Kind>` alias) through typed `Type_Decl` rows
//!   with typed `Type_Member` fields and `Type` leaves, plus typed
//!   `Import_Decl` rows (the canonical Container owner import and relative
//!   `./<Family>.js` cross-family specifiers); the generator never prints
//!   TypeScript type, member or import text (mechanism:
//!   `Machine::Render_Module`).
//! - Refuses a machine refusal as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not write the file; `Fn::Fn` owns the write decision.

/// Render one family as a TypeScript declaration module.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the TypeScript machine refuses the module.
pub fn Fn(Family:&Family_Model) -> ErrorResultType<String> {

	let mut Sections:Vec<Section> = vec![Section::Text(String::from(
		"// Common DTO declarations generated from \
		 Element/Maintain/DeriveDTO/Source/DTO/Manifest.\n// Do not \
		 edit by hand; run `Maintain Codegen DTO`.\n",
	))];

	let mut Imports:BBTreeMap<String, BBTreeSet<String>> = BBTreeMap::new();

	let Has_Row = Family.Items.iter().any(|Item| {
		matches!(Item.Kind, ::DeriveDTO::DTO::Model::Item_Kind::ModelItem_Kind::Struct)

			&& Item.Inner.is_none()
	});

	if Has_Row {
		Sections.push(Section::Import(New_Import_Decl(Import_Decl_Body {
			Names:vec![
				String::from("Container"),
				String::from("Kind"),
				String::from("NoFacets"),
			],
			From:String::from(
				"@codeeditorland/common/Target/Function/Container.js",
			),
			Type_Only:true,
		})));
	}

	for (Other, Name) in &Family.Imports {
		Imports.entry(Other.clone()).or_default().insert(Name.clone());
	}

	for (Other, Names) in Imports {
		Sections.push(Section::Import(New_Import_Decl(Import_Decl_Body {
			Names:Names.into_iter().collect(),
			From:format!("./{Other}.js"),
			Type_Only:true,
		})));
	}

	for Item in &Family.Items {
		for Declaration in super::TypeScript::Decl::Fn(Item) {
			Sections.push(Section::Type(Declaration));
		}
	}

	Machine::Entry::Render_Module::Fn(&New_Module(Module_Body { Sections }))
		.map_err(RuntimeErrorEnum::Manifest)
}

#[cfg(test)]
mod Tests {
	#[test]
	fn CrossFamilyImportsUseRelativeJavaScriptSpecifiers() {
		let Family = ::DeriveDTO::DTO::Model::Family_Model::ModelFamily_Model {
			Name:String::from("Document"),

			Outputs: ::DeriveDTO::DTO::Manifest::Outputs::ManifestOutputs {
				Sky:"Element/Sky/Source/Generated/DTO/Document.d.ts",

				Mountain:"Element/Mountain/Configuration/Generated/DTO/Document.rs",
			},

			Items:Vec::new(),

			Imports:vec![(
				String::from("LanguageFeature"),

				String::from("Span_Range_Struct"),
			)],
		};

		let Rendered = super::Fn(&Family).expect("render DTO family");

		assert!(
			Rendered.contains("./LanguageFeature.js"),

			"{Rendered}"
		);

		assert!(
			!Rendered.contains("from \"LanguageFeature\""),

			"{Rendered}"
		);
	}
}

use bbtree::unsync::{
	BBTreeMap,
	BBTreeSet,
};

use Syntactic::TypeScript::{
	Machine,
	Model::{
		Declare::Import_Decl::{
			Body as Import_Decl_Body,
			New as New_Import_Decl,
			DeclareImport_Decl as Import_Decl,
		},
		Module::{
			Body as Module_Body,
			New as New_Module,
			Section::ModuleSection as Section,
		},
	},
};

use ::DeriveDTO::DTO::Model::Family_Model::ModelFamily_Model as Family_Model;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

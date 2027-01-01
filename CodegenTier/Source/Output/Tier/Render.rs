//! # CodegenTier::Output::Tier::Render: render the tier mirror text
//!
//! ## Contract
//!
//! - `Fn(Element:&str) -> Type<String>`: render the tier mirror text from the
//!   one capability table through the TypeScript machine over the authored
//!   `Tier.ts` skeleton without the tsrs gate; the shared write stage gates the
//!   emitted `.ts` once at its real path.
//! - `MUST` refuse a capability whose default is not one of its values before
//!   rendering (mechanism: `Guard` mapped to `Enum::Manifest`).
//! - Refuses a missing resolution marker or `Tier` declaration as
//!   `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not check `Element`; the parameter is currently unused.
//! - Does not write or compare the mirror; `Fn::Fn` owns that decision.

/// Render the tier mirror text; `Element` is accepted for the mirror list but
/// currently unused.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a capability default is not one of its
/// values.
pub fn Fn(Element: &str) -> ErrorResultType<String> {
	let Capabilities = super::Table::Capabilities::All();

	for Each in &Capabilities {
		M!(Guard(
			Each.Values.contains(&Each.Default),
			RuntimeErrorEnum::Manifest(format!(
				"tier {} default `{}` is not one of its values",
				Each.Name, Each.Default
			))
		));
	}

	let _ = Element;

	let (Head, Rest) = super::Constants::Skeleton::Const
		.split_once(super::Constants::ResolutionMarker::Const)
		.ok_or_else(|| {
			RuntimeErrorEnum::Manifest(
				"tier skeleton has no resolution marker".to_string(),
			)
		})?;

	let (Middle, Tail) = Rest
		.split_once(super::Constants::TierSentinel::Const)
		.ok_or_else(|| {
			RuntimeErrorEnum::Manifest(
				"tier skeleton has no Tier declaration".to_string(),
			)
		})?;

	let mut Sections: Vec<Section> = Vec::new();

	Sections.push(Section::Text(Head.to_string()));

	for Each in &Capabilities {
		let Values: Vec<Value> = Each
			.Values
			.iter()
			.map(|Value| Value::String(Value.to_string()))
			.collect();

		Sections.push(Section::Declaration(New_Patch(Patch_Body {
			Name: format!("Tier{}Value", Each.Name),
			Value: Value::Union(Values),
			Kind: Kind::TypeAlias,
			Export: true,
			Doc: None,
			Type: None,
			Members: Vec::new(),
		})));
	}

	let mut Between = Hosted::Text::Builder::TextBuilderRow::New();

	Between
		.Text("\n\n")
		.Text(super::Constants::ResolutionMarker::Const)
		.Text(Middle);

	// Named optional properties for every tier key. `ImportMeta.env` is the
	// intersection of the index signature with this interface, so dotted
	// `import.meta.env.Tier<Capability>` reads are legal under Wind's
	// `noPropertyAccessFromIndexSignature` (TS4111) while every other key keeps
	// the index signature.
	Between.Text("\ninterface LandTierEnvironment {\n");

	for Each in &Capabilities {
		Between.Text(&format!("\treadonly Tier{}?: string;\n", Each.Name));
	}

	Between.Text("}\n");

	Sections.push(Section::Text(Between.Finish()));

	Sections.push(Section::Declaration(New_Patch(Patch_Body {
		Name:"Tier".to_string(),
		Value:Value::AsConst(Box::new(Value::Object_Spaced({
			let Eliminated:Vec<(String, Value)> =
				Capabilities
					.iter()
					.map(|Each| {
						// The third argument is the build-time define site
						// (`import.meta.env.Tier<Capability>`). Dotted access is
						// required: Vite and Rest fold only static member reads,
						// so a bracket lookup would survive into the bundle and
						// never see the define. `LandTierEnvironment` above adds
						// the named optional properties so dotted access stays
						// legal under Wind's `noPropertyAccessFromIndexSignature`
						// (TS4111); the intersection keeps the index signature for
						// every other key. It is emitted as verbatim source so
						// define substitution replaces it with a string literal
						// and the bundler constant-folds `Pick` (and any gate
						// reading the property) at build time. The `typeof` guard
						// keeps unbundled Node imports safe when
						// `import.meta.env` is absent.
						let Args = vec![
							Value::String(Each.Name.to_string()),
							Value::String(Each.Default.to_string()),
							Value::Raw(format!(
								"typeof import.meta.env === \"object\" ? import.meta.env.Tier{} : undefined",

								Each.Name
							)),
						];

						(
							Each.Name.to_string(),

							Value::Call {
								Name:"Pick".to_string(),
								Generic:vec![format!("Tier{}Value", Each.Name)],
								Args,
							},
						)
					})
					.collect();

			Eliminated
		}))),
		Kind:Kind::Const,
		Export:false,
		Doc:None,
		Type:None,
		Members:Vec::new(),
	})));

	Sections.push(Section::Text(Tail.to_string()));

	let Rendered = Syntactic::TypeScript::Machine::Entry::Render_Module::Fn(
		&New_Module(Module_Body { Sections }),
	)
	.map_err(RuntimeErrorEnum::Manifest)?;

	Ok(Rendered)
}

use Syntactic::TypeScript::Model::{
	Declare::{
		Kind::DeclareKindEnum as Kind,
		Patch::{Body as Patch_Body, New as New_Patch},
	},
	Module::{
		Body as Module_Body,
		New as New_Module,
		Section::ModuleSection as Section,
	},
	Value::ModelValueEnum as Value,
};
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

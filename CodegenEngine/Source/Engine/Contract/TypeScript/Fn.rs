//! # CodegenEngine::Engine::Contract::TypeScript::Fn: render the generated module for one operation
//!
//! ## Contract
//!
//! - `Fn(Record:&Operation) -> Result<String, Vec<String>>`: render the
//!   generated TypeScript module for one extracted operation through the
//!   render-only TypeScript machine, with the channel name, channel-to-route
//!   mapping and operation facts as typed `as const` declarations; the shared
//!   write stage gates the emitted `.ts` once at its real path.
//! - `MUST` declare the wire prefix once, in `WirePrefix` (Land policy, not an
//!   upstream fact).
//! - Refuses an identity that is not `VSCode.<channel>.<method>` (mechanism:
//!   `Parts` returns `Result<_, Vec<String>>`).
//!
//! ## Limits
//!
//! - Does not verify the generated module type-checks.
//! - Does not write the file; `Fn::Fn` owns placement.

/// Render the generated module for one operation.
///
/// # Errors
///
/// Returns every reason the operation identity could not be split into a
/// `VSCode` channel and method.
pub fn Fn(Record: &Operation) -> Result<String, Vec<String>> {
	let (Channel, Method) = super::Parts::Fn(&Record.Identity)?;

	let Wire = format!("{}:{Method}", super::WirePrefix::Const);

	let mut Head = Hosted::Text::Builder::TextBuilderRow::New();

	Head.Text("// Source: ").Text(&Record.Identity).Text("\n\n");

	Syntactic::TypeScript::Machine::Entry::Render_Module::Fn(&New_Module(
		Module_Body {
			Sections: vec![
				Section::Text(Head.Finish()),
				Section::Declaration(New_Patch(Patch_Body {
					Name: "LocalFileSystemChannel".to_string(),
					Value: Value::AsConst(Box::new(Value::String(
						Channel.to_string(),
					))),
					Kind: Kind::Const,
					Export: true,
					Doc: None,
					Type: None,
					Members: Vec::new(),
				})),
				Section::Declaration(New_Patch(Patch_Body {
					Name: "LocalFileSystemRoute".to_string(),
					Value: Value::AsConst(Box::new(Value::Object_Compact(
						vec![(
							"[LocalFileSystemChannel]".to_string(),
							Value::String(super::WirePrefix::Const.to_string()),
						)],
					))),
					Kind: Kind::Const,
					Export: true,
					Doc: None,
					Type: None,
					Members: Vec::new(),
				})),
				Section::Declaration(New_Patch(Patch_Body {
					Name: "FileStat".to_string(),
					Value: Value::AsConst(Box::new(Value::Object_Compact(
						vec![
							(
								"Channel".to_string(),
								Value::Reference(
									"LocalFileSystemChannel".to_string(),
								),
							),
							(
								"Command".to_string(),
								Value::String(Method.to_string()),
							),
							("Wire".to_string(), Value::String(Wire)),
							(
								"AwaitResult".to_string(),
								Value::Bool(Record.Outcome.Asynchronous),
							),
							("PropagateFailure".to_string(), Value::Bool(true)),
						],
					))),
					Kind: Kind::Const,
					Export: true,
					Doc: None,
					Type: None,
					Members: Vec::new(),
				})),
				Section::Text("\n".to_string()),
			],
		},
	))
	.map_err(|Each| vec![Each])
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
use ::Derive::IPC::Project::Operation::ProjectOperationRow as Operation;

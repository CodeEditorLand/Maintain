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
pub fn Fn(Record:&Operation) -> Result<String, Vec<String>> {
	let (Channel, Method) = super::Parts::Fn(&Record.Identity)?;

	let Wire = format!("{}:{Method}", super::WirePrefix::Const);

	let mut Head = Hosted::Text::Builder::Struct::New();

	Head.Text("// Source: ").Text(&Record.Identity).Text("\n\n");

	Syntactic::TypeScript::Machine::Entry::Render_Module::Fn(&Module {
		Sections:vec![
			Section::Text(Head.Finish()),
			Section::Declaration(Patch {
				Name:"LocalFileSystemChannel".to_string(),
				Value:Value::AsConst(Box::new(Value::String(
					Channel.to_string(),
				))),
				Kind:Kind::Const,
				Export:true,
				Doc:None,
				Type:None,
				Members:Vec::new(),
			}),
			Section::Declaration(Patch {
				Name:"LocalFileSystemRoute".to_string(),
				Value:Value::AsConst(Box::new(Value::Object_Compact(vec![(
					"[LocalFileSystemChannel]".to_string(),
					Value::String(super::WirePrefix::Const.to_string()),
				)]))),
				Kind:Kind::Const,
				Export:true,
				Doc:None,
				Type:None,
				Members:Vec::new(),
			}),
			Section::Declaration(Patch {
				Name:"FileStat".to_string(),
				Value:Value::AsConst(Box::new(Value::Object_Compact(vec![
					(
						"Channel".to_string(),
						Value::Reference("LocalFileSystemChannel".to_string()),
					),
					("Command".to_string(), Value::String(Method.to_string())),
					("Wire".to_string(), Value::String(Wire)),
					(
						"AwaitResult".to_string(),
						Value::Bool(Record.Outcome.Asynchronous),
					),
					("PropagateFailure".to_string(), Value::Bool(true)),
				]))),
				Kind:Kind::Const,
				Export:true,
				Doc:None,
				Type:None,
				Members:Vec::new(),
			}),
			Section::Text("\n".to_string()),
		],
	})
	.map_err(|Each| vec![Each])
}

use Syntactic::TypeScript::Model::{
	Declare::{Kind::Enum as Kind, Patch::Struct as Patch},
	Module::{Section::Enum as Section, Struct as Module},
	Value::Enum as Value,
};
use ::Derive::IPC::Project::Operation::Struct as Operation;

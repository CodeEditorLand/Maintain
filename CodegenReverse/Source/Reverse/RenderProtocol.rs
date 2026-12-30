//! # Codegen::Generator::Reverse::RenderProtocol: render the typed ExtHost protocol projection
//!
//! ## Contract
//!
//! - `Fn(Protocol:&Project::Protocol::Struct) -> Type<String>`: render the
//!   typed `ReverseProtocolProxyRow`, `ReverseProtocolShapeRow`,
//!   `ReverseProtocolProxies` and `ReverseProtocolShapes` projection from the
//!   derived ExtHost protocol projection; the shared write stage gates the
//!   emitted `.ts` once at its real path.
//! - `MUST` render rows in the deterministic order the derivation produced and
//!   never re-filter, re-order or de-duplicate them (mechanism: one pass over
//!   the projection).
//! - Refuses a non-`String` refusal as `Enum::Manifest`; the write stage owns
//!   the TypeScript gate.
//!
//! ## Limits
//!
//! - Renders only the ExtHost proxy rows and `$` method names; MainThread
//!   shapes, signatures, holes and inherited members stay out of the
//!   projection.

/// Render the typed ExtHost protocol projection.
///
/// Never fails; the caller's write stage gates the emitted TypeScript.
pub fn Fn(Protocol:&Projection) -> Type<String> {
	let mut Out = String::new();

	Out.push_str(
		"// Source facts: Target/Knowledge.redb#Store::Contract::Proxy and Target/Knowledge.redb#Store::Contract::Schema\n",
	);

	Out.push_str(
		"// Do not edit by hand; edit the Reverse generator and run `Maintain Codegen Reverse`.\n\n",
	);

	Out.push_str("export interface ReverseProtocolProxyRow {\n");

	Out.push_str("\treadonly ID: string;\n\n");

	Out.push_str("\treadonly Interface: string;\n");

	Out.push_str("}\n\n");

	Out.push_str("export interface ReverseProtocolShapeRow {\n");

	Out.push_str("\treadonly Name: string;\n\n");

	Out.push_str("\treadonly Methods: readonly string[];\n");

	Out.push_str("}\n\n");

	Out.push_str(
		"export const ReverseProtocolProxies: readonly ReverseProtocolProxyRow[] = [\n",
	);

	let Proxy_Blocks:Vec<String> = ::Runtime::Pool::Ordered::Fn::Fn(
		&Protocol.Proxies,
		|Row:&::DeriveReverse::Reverse::Project::Protocol::Proxy::Struct| -> Type<String> {
			Ok(format!(
				"\t{{\n\t\t\"ID\": \"{}\",\n\t\t\"Interface\": \"{}\"\n\t}},\n",
				Row.ID, Row.Interface,
			))
		},
	)?;

	Out.push_str(&Proxy_Blocks.join(""));

	Out.push_str("] as const;\n\n");

	Out.push_str(
		"export const ReverseProtocolShapes: readonly ReverseProtocolShapeRow[] = [\n",
	);

	let Shape_Blocks:Vec<String> = ::Runtime::Pool::Ordered::Fn::Fn(
		&Protocol.Shapes,
		|Row:&::DeriveReverse::Reverse::Project::Protocol::Shape::Struct| -> Type<String> {
			let mut Block = String::from("\t{\n");

			let _ = write!(Block, "\t\t\"Name\": \"{}\",\n", Row.Name);

			Block.push_str("\t\t\"Methods\": [\n");

			for (Index, Method) in Row.Methods.iter().enumerate() {
				let Comma = match Index + 1 < Row.Methods.len() {
					true => ",",

					false => "",
				};

				let _ = write!(Block, "\t\t\t\"{Method}\"{Comma}\n");
			}

			Block.push_str("\t\t]\n");

			Block.push_str("\t},\n");

			Ok(Block)
		},
	)?;

	Out.push_str(&Shape_Blocks.join(""));

	Out.push_str("] as const;\n");

	Ok(Out)
}

use std::fmt::Write as _;

use ::DeriveReverse::Reverse::Project::Protocol::Struct::Struct as Projection;
use ::Generator::Runtime::Error::Result::Type;

//! # Query::Demand::Evaluation::Lower: lower one pinned source and its import closure into a behavioral projection
//!
//! ## Contract
//!
//! - `Fn(Database, Input) -> String`: lowers the demanded module and every
//!   imported class module carried by `Input.Dependency` inside one tracked
//!   Salsa function, returning the projection or a refusal in `Lowered::Enum`.
//! - `MUST` project imported modules before the demanded module, passing the
//!   accumulated types as `Known`, so a type named across the module boundary
//!   is resolved by the same extraction kernel.
//! - `MUST` carry only the dependency types the demanded type actually names,
//!   transitively (`Derive::Run::Analyse::Closure`), and record every
//!   dependency's provenance in `SourceIdentity::Dependency`.
//! - `MUST` skip the demanded type when the demanded module reappears in its
//!   own closure through an import cycle: the demanded type is projected once,
//!   after every dependency, with the complete `Known` set (mechanism: the
//!   `Each.Path == Locator && Name == Symbol` guard in the loop).
//! - `MUST` stamp the same four fingerprints per carried type as
//!   `Derive::Run::Entry::Fn`, so a consumer can scope invalidation.
//!
//! ## Limits
//!
//! - Performs no Git or filesystem I/O; the closure texts were read at the
//!   pinned revision before this tracked function was called.

/// Lower one pinned source and its import closure into a behavioral
/// projection.
#[salsa::tracked]
pub(in crate::Query::Demand) fn Fn(
	Database:&dyn Store::Inventory::Query::Database::Trait::Trait,

	Input:SourceInput,
) -> String {
	let Text = Input.Text(Database);

	let Locator = Input.Locator(Database);

	let Revision = Input.Revision(Database);

	let Symbol = Input.Symbol(Database);

	let Encoded = Input.Dependency(Database);

	let Dependencies:Vec<Dependency> = match serde_json::from_str(&Encoded) {
		Ok(It) => It,

		Err(Cause) => {
			return Refused(format!("dependency closure: {Cause}"));
		},
	};

	// Parse the demanded module without refusing its imports: the import
	// declarations were resolved into `Dependencies` before this tracked
	// function ran, so a module that carries one is no longer refused here.
	if let Err(Cause) = Extract::Import::Read::Fn(&Text, &Locator) {
		return Refused(Cause.join("; "));
	}

	let mut Known:Vec<Type> = Vec::new();

	let mut Provenance:Vec<SourceIdentity> = Vec::new();

	let mut SymbolCount = 0usize;

	let mut Supported = 0usize;

	let mut Unsupported = 0usize;

	let mut Note:Vec<String> = Vec::new();

	for Each in &Dependencies {
		for Name in &Each.Names {
			// A cycle can bring the demanded module back into its own
			// closure. Its demanded type is projected below, once, with the
			// complete `Known` set; projecting it again as a dependency would
			// leave two types with the demanded name and make the reply look
			// ambiguous. The module's other imported types still project here.
			if Each.Path == Locator && Name.as_str() == Symbol.as_str() {
				continue;
			}

			let Dep = match Extract::Projection::Fn::Fn(
				&Extract::Contract::Request::Struct {
					Known:&Known,

					Path:&Each.Path,

					Revision:&Revision,

					Text:&Each.Text,

					Type:Name,
				},
			) {
				Ok(It) => It,

				Err(Cause) => {
					return Refused(format!(
						"imported type `{Name}` from `{}`: {}",
						Each.Path,
						Cause.join("; ")
					));
				},
			};

			Known.extend(Dep.Module.Type);

			Provenance.push(Dep.Source);

			SymbolCount += Dep.Diagnostic.Symbol;

			Supported += Dep.Diagnostic.Supported;

			Unsupported += Dep.Diagnostic.Unsupported;

			for Each in Dep.Diagnostic.Note {
				Note.push(format!("{Name}: {Each}"));
			}
		}
	}

	let mut Projection =
		match Extract::Projection::Fn::Fn(&Extract::Contract::Request::Struct {
			Known:&Known,

			Path:&Locator,

			Revision:&Revision,

			Text:&Text,

			Type:&Symbol,
		}) {
			Ok(It) => It,

			Err(Cause) => {
				return Refused(Cause.join("; "));
			},
		};

	Projection.Source.Dependency = Provenance;

	// Only the dependency types this type names, transitively: an unrelated
	// import is redundant knowledge and must not fail the consumer's build.
	let Needed = Closure(&Projection.Module.Type, &Known);

	Projection.Module.Type.extend(Needed);

	let Source = Digest(Text.as_bytes());

	let Documentation = Digest(Comments(&Text).as_bytes());

	let Fingerprints:Vec<Fingerprint> = Projection
		.Module
		.Type
		.iter()
		.map(|Each| {
			Fingerprint {
				Behaviour:Behaviour(std::slice::from_ref(Each)),

				Contract:Contract(std::slice::from_ref(Each)),

				Documentation,

				Source,
			}
		})
		.collect();

	for (Each, One) in Projection.Module.Type.iter_mut().zip(Fingerprints) {
		Each.Fingerprint = One;
	}

	Projection.Diagnostic.Symbol += SymbolCount;

	Projection.Diagnostic.Supported += Supported;

	Projection.Diagnostic.Unsupported += Unsupported;

	Projection.Diagnostic.Note.extend(Note);

	// `Extract::Projection::Fn::Fn` stamps the projection's own fingerprint, so
	// there is no second hashing pass here: one kernel, one identity.
	M!(Take_Ok_Or(
		serde_json::to_string(&Lowered::Projection(Projection)),
		It,
		Cause,
		Refused(Cause.to_string())
	))
}
use ::Derive::Editor::Extract;
use ::Derive::Editor::Project::Contract::Fingerprint::Struct as Fingerprint;
use ::Derive::Editor::Project::Contract::SourceIdentity::Struct as SourceIdentity;
use ::Derive::Editor::Project::Model::Type::Struct as Type;
use crate::Derive::Run::Analyse::Closure::Fn as Closure;
use crate::Derive::Run::Fingerprint::Behaviour::Fn as Behaviour;
use crate::Derive::Run::Fingerprint::Comments::Fn as Comments;
use crate::Derive::Run::Fingerprint::Contract::Fn as Contract;
use crate::Derive::Run::Fingerprint::Digest::Fn as Digest;
use super::{
	Dependency::Struct as Dependency,
	Lowered::Enum as Lowered,
	Refused::Fn as Refused,
	SourceInput::Struct as SourceInput,
};

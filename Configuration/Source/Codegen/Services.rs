//! # Codegen::Services: the Sky bridge service-bag declarations from an authored manifest
//!
//! ## Contract
//!
//! - `Manifest`: the authored `Element/Sky/Model/Services.json` row set: the
//!   header, the `__CEL_SERVICES__` declaration, and one `Row` per
//!   `Services.d.ts` interface, bag key or derived shape.
//! - `Read(LandRoot:&Path) -> Type<Manifest>`: read and parse the authored
//!   manifest; a missing or malformed file is `Enum::Manifest`.
//! - `Facts(LandRoot:&Path) -> Type<(Vec<Store::Service::Type>,
//!   Vec<Store::Schema::Type>)>`: read the `services` and `schemas` fact rows
//!   through `Build::Fact::Read` from the generated fact tree (or the legacy
//!   store when enabled).
//! - `Validate(Manifest, Services, Schemas) -> Result<(), String>`: every
//!   interface/bag row names one unique row; every fact reference resolves by
//!   ID, module, line and `SourceSha256`; every non-empty `FactMember` exists
//!   in its upstream schema; no interface or bag key repeats.
//! - `Render(Manifest) -> Type<String>`: emit the exact `Services.d.ts` text
//!   through the TypeScript machine from the manifest's `Header`, `Doc`,
//!   `Members`, `BagKeys` and parsed `Declare`; the shared
//!   `Codegen::Table::Validate` gate validates the TypeScript, and `Fn` hands
//!   the text to `Codegen::Emit::Write`, which stamps provenance, inlines and
//!   compares before writing.
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the manifest and
//!   facts, validate, render, validate the TypeScript, write
//!   `Element/Sky/Source/Function/Sky/Bridge/Services.d.ts` through
//!   `Codegen::Emit::Write` only when its bytes differ and `DryRun` is false,
//!   and return whether it changed.
//! - `MUST` read the committed declarations through the shared
//!   `Syntactic::TypeScript::Parse` boundary and `Machine::Read`, never a local
//!   `oxc_parser::Parser::new` (mechanism: `Interfaces`, `Bag_Keys`).
//! - `MUST` refuse a manifest row whose fact does not resolve to the committed
//!   fact tree (mechanism: `Resolve` over `Build::Fact::Read` rows).
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`
//!   and compares without writing).
//! - Refuses an unreadable manifest, an unresolved fact, an absent fact member
//!   or a write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not extract new fact rows from upstream; the authored manifest names
//!   the rows Rest already generated.
//! - Does not verify the rendered declarations type-check against the upstream
//!   interfaces; `FactMember` records the member name and
//!   `Gate::Services_Parity` checks it exists in the schema row.
//! - Does not check the result of `create_dir_all`; the generated directory
//!   already exists in the tree.
//! - The committed `Services.d.ts` predates the OXC `Module` codegen format:
//!   `Codegen_DryRun_Unchanged` compares it with the renderer at check time,
//!   and a `Maintain Codegen Services` run is the regeneration follow-up
//!   (interface members collapse to one line, object type literals expand to
//!   one member per line, blank lines and trailing commas drop).
//!
//! Because: the service bag is a projection of the authored manifest plus the
//! Rest fact tree, so the generator, the parity gate and `Codegen --Check`
//! compare the same rows.

use std::{collections::BTreeMap, path::Path};

use oxc_ast::ast::{
	Declaration as OxcDeclaration,
	PropertyKey,
	Statement,
	TSSignature,
};
use Syntactic::TypeScript::Model::{Kind, Module, Patch, Section, Value};

use crate::Runtime::Error::{Enum, Result::Type};

/// The provenance producer stamped on the generated Services declarations.
const Producer:&str = "Maintain Codegen Services";

/// The authored manifest that owns the interface rows.
const Manifest_Path:&str = "Element/Sky/Model/Services.json";

/// The generated declarations.
const Target:&str = "Element/Sky/Source/Function/Sky/Bridge/Services.d.ts";

/// One reference to a Rest fact row.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct FactRef {
	/// `services` or `schemas`.
	pub Table:String,

	/// The fact row ID (`services.json` ID or `schemas.json` ID).
	pub ID:String,

	/// The service symbol for a `services` row; empty for a schema row.
	pub Symbol:String,

	/// The tree-relative module that declares the row.
	pub Module:String,

	/// The declaration line, as recorded by Rest.
	pub Line:Option<u32>,

	/// The SHA-256 of the declaring file.
	pub SourceSha256:String,
}

/// One member of an interface row.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Member {
	/// The exact TypeScript member text, including its leading doc comment.
	pub TS:String,

	/// The upstream schema member name, or null when the schema has no row.
	pub FactMember:Option<String>,
}

/// One key of the `CelServicesProbe` bag.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct BagKey {
	/// The key name as written in the interface.
	pub Name:String,

	/// The exact TypeScript key text, including its leading doc comment.
	pub TS:String,

	/// The Rest fact row behind the key, or null for a purely authored key.
	pub Fact:Option<FactRef>,

	/// The upstream schema member name, or null.
	pub FactMember:Option<String>,
}

/// The derivation of a row with no single upstream interface.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Derived {
	/// The fact rows the shape is derived from.
	pub From:Vec<FactRef>,

	/// Why the shape is authored rather than a direct subset.
	pub Why:String,
}

/// One `Services.d.ts` interface, bag or derived row.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Row {
	/// The TypeScript interface name.
	pub Name:String,

	/// `Interface`, `Bag` or `Derived`.
	pub Kind:String,

	/// The doc comment that precedes the interface, or an empty string.
	pub Doc:String,

	/// The upstream fact row for an `Interface` or `Bag`, or null.
	pub Fact:Option<FactRef>,

	/// The derivation for a `Derived` row, or null.
	pub Derived:Option<Derived>,

	/// The top-level members, in source order.
	pub Members:Vec<Member>,

	/// The `CelServicesProbe` keys, in source order.
	pub BagKeys:Vec<BagKey>,
}

/// The authored Services manifest.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Manifest {
	/// The manifest schema tag.
	pub Schema:String,

	/// The tree-relative generated file this manifest renders.
	pub Source:String,

	/// The leading comment block of `Services.d.ts`.
	pub Header:String,

	/// The `__CEL_SERVICES__` declaration line.
	pub Declare:String,

	/// The interface after which the declaration is emitted.
	pub DeclareAfter:String,

	/// The interface rows, in source order.
	pub Interfaces:Vec<Row>,
}

/// Read the authored Services manifest.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the file is missing, unreadable or malformed.
pub fn Read(LandRoot:&Path) -> Type<Manifest> {
	let Path = LandRoot.join(Manifest_Path);

	let Text = std::fs::read_to_string(&Path).map_err(|Cause| {
		Enum::Manifest(format!("services manifest {}: {Cause}", Path.display()))
	})?;

	serde_json::from_str(&Text).map_err(|Cause| {
		Enum::Manifest(format!("services manifest {}: {Cause}", Path.display()))
	})
}

/// Read the `services` and `schemas` fact rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a fact tree cannot be parsed.
pub fn Facts(
	LandRoot:&Path,
) -> Type<(Vec<Store::Service::Type>, Vec<Store::Schema::Type>)> {
	let StorePath = LandRoot.join("Target").join("Knowledge.redb");

	let Services =
		crate::Build::Fact::Read(&StorePath, "services", Store::Service::Read)
			.map_err(Enum::Manifest)?;

	let Schemas =
		crate::Build::Fact::Read(&StorePath, "schemas", Store::Schema::Read)
			.map_err(Enum::Manifest)?;

	Ok((Services, Schemas))
}

/// Check that a fact reference resolves to the committed fact row by ID,
/// module, line and `SourceSha256`.
fn Resolve(
	Fact:&FactRef,

	Services:&[Store::Service::Type],

	Schemas:&[Store::Schema::Type],
) -> Result<(), String> {
	match Fact.Table.as_str() {
		"services" => {
			let Row = Services
				.iter()
				.find(|Each| Each.ID == Fact.ID && Each.Symbol == Fact.Symbol)
				.ok_or_else(|| {
					match Services.iter().find(|Each| Each.ID == Fact.ID) {
						Some(Other) => {
							format!(
								"service {} symbol `{}` differs from manifest `{}`",
								Fact.ID, Other.Symbol, Fact.Symbol
							)
						},

						None => {
							format!(
								"service {} is absent from the fact tree",
								Fact.ID
							)
						},
					}
				})?;

			Evidence(
				&Fact.ID,
				&Fact.Module,
				Fact.Line,
				&Fact.SourceSha256,
				&Row.Module,
				Row.Line,
				Row.SourceSha256.as_deref(),
			)
		},

		"schemas" => {
			let Row = Schemas
				.iter()
				.find(|Each| Each.ID == Fact.ID)
				.ok_or_else(|| {
					format!("schema {} is absent from the fact tree", Fact.ID)
				})?;

			if !Fact.Symbol.is_empty() && Row.Name != Fact.Symbol {
				return Err(format!(
					"schema {} name `{}` differs from manifest `{}`",
					Fact.ID, Row.Name, Fact.Symbol
				));
			}

			Evidence(
				&Fact.ID,
				&Fact.Module,
				Fact.Line,
				&Fact.SourceSha256,
				&Row.Module,
				Row.Line,
				Row.SourceSha256.as_deref(),
			)
		},

		Other => Err(format!("unknown fact table `{Other}` for {}", Fact.ID)),
	}
}

/// Compare a manifest fact reference's evidence with the fact row.
fn Evidence(
	ID:&str,

	Module:&str,

	Line:Option<u32>,

	SourceSha256:&str,

	Actual_Module:&str,

	Actual_Line:Option<u32>,

	Actual_SourceSha256:Option<&str>,
) -> Result<(), String> {
	if Module != Actual_Module {
		return Err(format!(
			"{ID}: module `{Module}` differs from fact `{Actual_Module}`"
		));
	}

	if Line != Actual_Line {
		return Err(format!(
			"{ID}: line {:?} differs from fact {:?}",
			Line, Actual_Line
		));
	}

	match Actual_SourceSha256 {
		Some(Value) if Value == SourceSha256 => Ok(()),

		Some(Value) => {
			Err(format!(
				"{ID}: SourceSha256 `{SourceSha256}` differs from fact `{Value}`"
			))
		},

		None => Err(format!("{ID}: fact row has no SourceSha256")),
	}
}

/// Resolve a `schemas` fact reference to its schema row.
fn Schema_For<'Each>(
	Fact:&FactRef,

	Schemas:&'Each [Store::Schema::Type],
) -> Result<&'Each Store::Schema::Type, String> {
	if Fact.Table != "schemas" {
		return Err(format!("fact {} is not a schema row", Fact.ID));
	}

	Schemas.iter().find(|Each| Each.ID == Fact.ID).ok_or_else(|| {
		format!("schema {} is absent from the fact tree", Fact.ID)
	})
}

/// Require `Name` to be one of `Schema`'s recorded member names.
fn Member_Exists(
	Schema:&Store::Schema::Type,

	Name:&str,

	Owner:&str,
) -> Result<(), String> {
	match Schema.Members.iter().any(|Each| Each.Name == Name) {
		true => Ok(()),

		false => {
			Err(format!(
				"{Owner}: fact member `{Name}` is absent from schema {}",
				Schema.ID
			))
		},
	}
}

/// Validate the manifest against the fact rows.
///
/// # Errors
///
/// Returns a message naming the first unresolved fact, absent fact member,
/// duplicate interface or duplicate bag key.
pub fn Validate(
	Manifest:&Manifest,

	Services:&[Store::Service::Type],

	Schemas:&[Store::Schema::Type],
) -> Result<(), String> {
	if Manifest.Source != Target {
		return Err(format!(
			"manifest source `{}` differs from target {Target}",
			Manifest.Source
		));
	}

	let mut Names:BTreeMap<&str, usize> = BTreeMap::new();

	let mut Bags = 0usize;

	for Row in &Manifest.Interfaces {
		*Names.entry(Row.Name.as_str()).or_default() += 1;

		match Row.Kind.as_str() {
			"Bag" => {
				Bags += 1;

				if let Some(Fact) = &Row.Fact {
					Resolve(Fact, Services, Schemas)
						.map_err(|Why| format!("bag {}: {Why}", Row.Name))?;
				}

				if Row.BagKeys.is_empty() {
					return Err(format!("bag {} has no keys", Row.Name));
				}

				let mut Keys:BTreeMap<&str, usize> = BTreeMap::new();

				for Key in &Row.BagKeys {
					*Keys.entry(Key.Name.as_str()).or_default() += 1;

					if let Some(Fact) = &Key.Fact {
						Resolve(Fact, Services, Schemas).map_err(|Why| {
							format!("bag key {}: {Why}", Key.Name)
						})?;

						if let Some(Member) = &Key.FactMember {
							if Fact.Table == "schemas" {
								let Schema = Schema_For(Fact, Schemas)?;

								Member_Exists(
									Schema,
									Member,
									&format!("bag key {}", Key.Name),
								)?;
							}
						}
					} else if Key.FactMember.is_some() {
						return Err(format!(
							"bag key {} names a fact member without a fact row",
							Key.Name
						));
					}
				}

				for (Name, Count) in &Keys {
					if *Count != 1 {
						return Err(format!(
							"bag key {Name} appears {Count} times in {}",
							Row.Name
						));
					}
				}
			},

			"Interface" => {
				let Fact = Row.Fact.as_ref().ok_or_else(|| {
					format!("interface {} has no fact row", Row.Name)
				})?;

				Resolve(Fact, Services, Schemas)
					.map_err(|Why| format!("interface {}: {Why}", Row.Name))?;

				let Schema = Schema_For(Fact, Schemas)
					.map_err(|Why| format!("interface {}: {Why}", Row.Name))?;

				for Member in &Row.Members {
					if let Some(Name) = &Member.FactMember {
						Member_Exists(
							Schema,
							Name,
							&format!("interface {}", Row.Name),
						)?;
					}
				}
			},

			"Derived" => {
				if Row.Fact.is_some() {
					return Err(format!(
						"derived row {} must use Derived::From, not Fact",
						Row.Name
					));
				}

				let Derived = Row.Derived.as_ref().ok_or_else(|| {
					format!("derived row {} has no derivation", Row.Name)
				})?;

				if Derived.From.is_empty() {
					return Err(format!(
						"derived row {} names no source fact",
						Row.Name
					));
				}

				let mut Schema = None;

				for Fact in &Derived.From {
					Resolve(Fact, Services, Schemas).map_err(|Why| {
						format!("derived row {}: {Why}", Row.Name)
					})?;

					if Schema.is_none() && Fact.Table == "schemas" {
						Schema = Some(Schema_For(Fact, Schemas)?);
					}
				}

				for Member in &Row.Members {
					if let Some(Name) = &Member.FactMember {
						let Schema = Schema.ok_or_else(|| {
							format!(
								"derived row {} names fact member `{Name}` without a schema source",
								Row.Name
							)
						})?;

						Member_Exists(
							Schema,
							Name,
							&format!("derived row {}", Row.Name),
						)?;
					}
				}
			},

			Other => {
				return Err(format!(
					"row {} has unknown kind `{Other}`",
					Row.Name
				));
			},
		}
	}

	for (Name, Count) in &Names {
		if *Count != 1 {
			return Err(format!(
				"interface {Name} appears {Count} times in the manifest"
			));
		}
	}

	if Bags != 1 {
		return Err(format!(
			"manifest has {Bags} bag rows, expected exactly 1"
		));
	}

	Ok(())
}

/// Render the exact `Services.d.ts` text from the manifest.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the authored `Declare` does not parse or the
/// rendered module does not parse.
pub fn Render(Manifest:&Manifest) -> Type<String> {
	let mut Head = Manifest.Header.clone();

	Head.push_str("\n\n");

	let mut Sections:Vec<Section> = vec![Section::Text(Head)];

	for Row in &Manifest.Interfaces {
		let Members:Vec<String> = Row
			.Members
			.iter()
			.map(|Each| Each.TS.clone())
			.chain(Row.BagKeys.iter().map(|Each| Each.TS.clone()))
			.collect();

		let Doc = match Row.Doc.is_empty() {
			true => None,

			false => Some(Row.Doc.clone()),
		};

		Sections.push(Section::Declaration(Patch {
			Name:Row.Name.clone(),
			Value:Value::Raw(String::new()),
			Kind:Kind::Interface,
			Export:false,
			Doc,
			Type:None,
			Members,
		}));

		if Row.Name == Manifest.DeclareAfter {
			Sections.push(Section::Declaration(
				Syntactic::TypeScript::Machine::Declare(&Manifest.Declare)
					.map_err(Enum::Manifest)?,
			));
		}
	}

	Sections.push(Section::Text("\n".to_string()));

	Syntactic::TypeScript::Machine::Module(&Module { Sections })
		.map_err(Enum::Manifest)
}

/// The interface names declared in a `Services.d.ts` text.
pub fn Interfaces(Text:&str) -> Vec<String> {
	match Syntactic::TypeScript::Machine::Read(Text) {
		Ok(Machine) => {
			Machine
				.Model
				.Declarations
				.iter()
				.filter(|Each| Each.Kind == Kind::Interface)
				.map(|Each| Each.Name.clone())
				.collect()
		},

		Err(_) => Vec::new(),
	}
}

/// The top-level key names of the `CelServicesProbe` bag in a `Services.d.ts`
/// text.
pub fn Bag_Keys(Text:&str) -> Vec<String> {
	let Allocator = oxc_allocator::Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::File(&Allocator, Text, "Services.d.ts");

	if !Parsed.diagnostics.is_empty() {
		return Vec::new();
	}

	let mut Out = Vec::new();

	for Each in &Parsed.program.body {
		let Decl = match Each {
			Statement::TSInterfaceDeclaration(Decl) => Some(&**Decl),

			Statement::ExportDeclaration(One) => {
				match &One.declaration {
					OxcDeclaration::TSInterfaceDeclaration(Decl) => {
						Some(&**Decl)
					},

					_ => None,
				}
			},

			_ => None,
		};

		let Some(Decl) = Decl else {
			continue;
		};

		if Decl.id.name.as_str() != "CelServicesProbe" {
			continue;
		}

		for Signature in &Decl.body.body {
			let Key = match Signature {
				TSSignature::TSPropertySignature(Signature) => &Signature.key,

				TSSignature::TSMethodSignature(Signature) => &Signature.key,

				_ => continue,
			};

			let Name = match Key {
				PropertyKey::StaticIdentifier(ID) => ID.name.to_string(),

				PropertyKey::StaticStringLiteral(Text) => {
					Text.value.as_str().unwrap_or_default().to_string()
				},

				_ => continue,
			};

			if !Name.is_empty() {
				Out.push(Name);
			}
		}

		break;
	}

	Out
}

/// Emit the Sky bridge Services declarations from the authored manifest and
/// the Rest fact rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the manifest or facts cannot be read, the
/// manifest does not validate, the generated TypeScript does not parse, or the
/// target cannot be compared or written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let Manifest = Read(LandRoot)?;

	let (Services, Schemas) = Facts(LandRoot)?;

	Validate(&Manifest, &Services, &Schemas).map_err(Enum::Manifest)?;

	let Rendered = Render(&Manifest)?;

	let Text = super::Table::Validate("Services", &Rendered)?;

	let TargetPath = LandRoot.join(Target);

	let Emitted =
		super::Emit::Write(&TargetPath, &Text, Producer, DryRun, None)?;

	Ok(Emitted.Changed)
}

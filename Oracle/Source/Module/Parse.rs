//! # Oracle::Module::Parse: read one source module and answer what it declares
//!
//! ## Contract
//!
//! - `Fn(Text:&str, Path:&str, Revision:&str) -> Result<Report, String>`: read
//!   one source module and answer what it declares.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Module`; the parent module owns the shared contract.

/// Read one source module and answer what it declares.
///
/// # Errors
///
/// Returns an error for an unsupported extension, for any parse diagnostic, or
/// for a top-level interface or class declared twice in the same file.
pub fn Fn(Text:&str, Path:&str, Revision:&str) -> Result<Report, String> {

	let Language = LanguageOf(Path)?;

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn::Fn(&Allocator, Text, Language);

	match Parsed.diagnostics.is_empty() {
		true => {},

		false => {
			let Errors:Vec<String> = Parsed
				.diagnostics
				.iter()
				.map(|Each| Each.to_string())
				.collect();

			return Err(format!("{}: parse diagnostics: {:?}", Path, Errors));
		},
	}

	let Program = Parsed.program;

	let Sheet = Sheet { Digest:Hash(Text.as_bytes()), Path, Revision, Text };

	// Two passes: heritage resolves against names, so every name has to be
	// known before any member list is built.
	let mut Interfaces:Vec<(&str, &TSInterfaceDeclaration)> = Vec::new();

	let mut Classes:Vec<(&str, &Class)> = Vec::new();

	for Each in &Program.body {
		match NodeOf(Each) {
			Some(Node::Interface(It)) => {
				let Name = It.id.name.as_str();

				match Interfaces.iter().any(|(Existing, _)| *Existing == Name) {
					true => {
						return Err(format!(
							"{}: interface {} declared twice",

							Path, Name
						));
					},

					false => {},
				}

				Interfaces.push((Name, It));
			},

			Some(Node::Class(It)) => {
				match &It.id {
					Some(ID) => {
						let Name = ID.name.as_str();

						match Classes
							.iter()
							.any(|(Existing, _)| *Existing == Name)

						{
							true => {
								return Err(format!(
									"{}: class {} declared twice",

									Path, Name
								));
							},

							false => {},
						}

						Classes.push((Name, It));
					},

					None => {},
				}
			},

			_ => {},
		}
	}

	let mut Report = Report {
		Declarations:Vec::new(),

		Demands:Vec::new(),

		Exports:Vec::new(),

		Imports:Vec::new(),

		Language:LanguageName(Path),

		Path:Path.to_string(),

		Proxies:Vec::new(),

		Revision:Revision.to_string(),

		Schema:Schema.to_string(),

		SourceSHA256:Sheet.Digest.clone(),

		Status:Observed.to_string(),

		Unresolved:Vec::new(),
	};

	for Each in &Program.body {
		match Each {
			Statement::ImportDeclaration(It) => {
				Report.Imports.push(ImportOf(It));
			},

			Statement::ExportNamedDeclaration(It) => {
				for Spec in &It.specifiers {
					Report.Exports.push(NameOfExport(&Spec.exported));
				}
			},

			Statement::ExportAllDeclaration(_) => {
				Report.Exports.push("*".to_string());
			},

			Statement::ExportDefaultDeclaration(_) => {
				Report.Exports.push("default".to_string());
			},

			_ => {},
		}

		match NodeOf(Each) {
			Some(It) => {
				Declarations(&Sheet, &mut Report, It, &Interfaces, &Classes);
			},

			None => {},
		}

		match Each {
			Statement::FunctionDeclaration(It) => {
				match &It.id {
					Some(ID) => {
						let Name = ID.name.to_string();

						let Returns = It.return_type.as_ref().map(|Each| {
							Slice(Sheet.Text, Each.type_annotation.span())
								.to_string()
						});

						Report.Declarations.push(Declaration {
							Evidence:Sheet.Record(It.span),

							Heritage:Vec::new(),

							Kind:Kind::Function,

							Members:vec![Member {
								Name:"call".to_string(),

								Kind:MemberKind::Method,

								Parameters:Parameters(&Sheet, &It.params),

								Type:Returns,

								Optional:false,

								Static:false,

								Coverage:Coverage::Declared,

								Evidence:Sheet.Record(It.span),
							}],

							Name,

							Target:None,
						});
					},

					None => {},
				}
			},

			_ => {},
		}

		match VariableOf(Each) {
			Some(It) => {
				Variables(&Sheet, &mut Report, It);
			},

			None => {},
		}
	}

	Report.Demands.push(
		"Resolve imported and inherited symbols across module boundaries"
			.to_string(),
	);

	Report.Demands.push(
		"Extract guards, ownership, cancellation and behavioural evidence"
			.to_string(),
	);

	Report.Demands.push(
		"Do not treat this report as a Plan or as a qualification".to_string(),
	);

	Ok(Report)
}

use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::ast::{
		Class,
		Statement,
		TSInterfaceDeclaration,
	},
};

use Syntactic::TypeScript::Oxc::GetSpan;

use crate::{
	Build::{
		ImportOf::Fn as ImportOf,
		NameOfExport::Fn as NameOfExport,
		Parameters::Fn as Parameters,
	},
	Contract::{
		Observed::Const as Observed,
		Schema::Const as Schema,
	},
	Module::{
		Declarations::Fn as Declarations,
		Node::ModuleNode as Node,
		NodeOf::Fn as NodeOf,
		Sheet::ModuleSheet as Sheet,
		VariableOf::Fn as VariableOf,
		Variables::Fn as Variables,
	},
	Record::{
		Coverage::RecordCoverageEnum as Coverage,
		Declaration::RecordDeclaration as Declaration,
		Kind::RecordKindEnum as Kind,
		Member::RecordMember as Member,
		MemberKind::RecordMemberKind as MemberKind,
		Report::RecordReportRow as Report,
	},
	Support::{
		Hash::Fn as Hash,
		LanguageName::Fn as LanguageName,
		LanguageOf::Fn as LanguageOf,
		Slice::Fn as Slice,
	},
};

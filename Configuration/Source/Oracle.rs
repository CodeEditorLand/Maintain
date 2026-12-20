//! # Oracle: the declaration surface of upstream source, read from pinned text
//!
//! ## Contract
//!
//! - `Fn(Text, Path, Revision) -> Result<Report, String>`: parse one source
//!   module with OXC and report its top-level declarations, members (declared
//!   plus same-file inherited), proxies, imports, exports and unresolved items.
//! - `Tree(Source) -> Corpus`: run `Fn` over every module a `Source` exposes,
//!   recording skipped files and ignored extensions.
//! - `Source`: a pinned source of module paths and bytes, labelled with one
//!   revision.
//! - `Working`: a working-tree source labelled with a caller-asserted revision.
//! - `Git`: a source pinned to a 40-character commit ID in a Git repository.
//! - `MUST` record `Evidence` for every declaration and member: source SHA-256,
//!   byte range, line range and span SHA-256.
//! - `MUST` return parse diagnostics instead of a partial report (mechanism:
//!   `Result`).
//! - Refuses an unsupported extension (`.vue`, etc.): `LanguageOf` returns an
//!   error (mechanism: `Result`).
//! - Refuses a top-level interface or class declared twice in one file
//!   (mechanism: `Result`).
//! - Refuses a heritage clause whose base is not declared in the same file:
//!   named in `Unresolved` (mechanism: `match`).
//! - Refuses a class `extends` expression that is not a bare identifier: named
//!   in `Unresolved` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not resolve imports or heritage across module boundaries; such names
//!   are listed in `Unresolved` or `Demands`.
//! - Does not infer a missing type annotation; records `Type: None`.
//! - Records a top-level `const` only when it binds an object literal.
//! - Does not report reachability: a declared operation that is never called is
//!   still declared.
//! - Does not treat a `Report` or `Corpus` as a Plan or as a qualification.
//!
//! Because: a name list is not a requirement; spans let a consumer re-read
//! and verify the claim.
//!
//! Cohesive mechanism: the report schema types, `Fn`, `Tree` and the `Source`
//! implementations form one declaration-surface mechanism; splitting the
//! schema types would weaken the contract.

use std::{
	path::{Path, PathBuf},
	str::FromStr,
};

use bbtree::unsync::BBTreeMap;

use oxc_allocator::Allocator;

use oxc_ast::ast::{
	Argument,
	BindingPattern,
	Class,
	ClassElement,
	Declaration as AstDeclaration,
	Expression,
	FormalParameters,
	ImportDeclaration,
	ImportDeclarationSpecifier,
	ImportOrExportKind,
	MethodDefinitionKind,
	ModuleExportName,
	ObjectPropertyKind,
	PropertyKey,
	Statement,
	TSEnumDeclaration,
	TSEnumMemberName,
	TSInterfaceDeclaration,
	TSPropertySignature,
	TSSignature,
	TSType,
	TSTypeAliasDeclaration,
	TSTypeName,
	VariableDeclaration,
};

use oxc_parser::Parser;

use oxc_span::{GetSpan, SourceType, Span};

use serde::Serialize;

use sha2::{Digest, Sha256};

use walkdir::WalkDir;

/// The report's schema name. Bumped when a consumer must change.
pub const Schema:&str = "Maintain.Oracle/2";

/// What the report observed, and how far it got.
pub const Observed:&str = "ObservedSyntaxPlusSameFileHeritage";

/// A declaration's position in a pinned source, and the digest of its bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Evidence {

	/// The source revision the bytes belong to.
	pub Revision:String,

	/// The source path, relative to the source origin.
	pub Path:String,

	/// SHA-256 of the whole source file.
	pub SourceSha256:String,

	/// Start byte offset of the declaration span.
	pub StartByte:u32,

	/// End byte offset (exclusive) of the declaration span.
	pub EndByte:u32,

	/// One-based start line of the span.
	pub StartLine:u32,

	/// One-based end line of the span.
	pub EndLine:u32,

	/// SHA-256 of the exact bytes in the span.
	pub SpanSha256:String,
}

/// One parameter of a declared callable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Parameter {

	/// The parameter name, or its source text for a non-identifier pattern.
	pub Name:String,

	/// The declared type text, or `None` when unannotated.
	pub Type:Option<String>,

	/// Whether the parameter is marked optional.
	pub Optional:bool,

	/// Whether this is the rest parameter.
	pub Rest:bool,

	/// The default-value text, or `None` when absent.
	pub Default:Option<String>,
}

/// Where a member came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Coverage {

	/// Declared on the type itself.
	Declared,

	/// Inherited from a base declared in the same file.
	Inherited,
}

/// What kind of declaration a top-level statement is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Kind {

	/// An interface declaration.
	Interface,

	/// A class declaration.
	Class,

	/// An enum declaration.
	Enum,

	/// A type alias declaration.
	TypeAlias,

	/// A function declaration.
	Function,

	/// A variable declaration binding an object literal.
	Variable,
}

/// What kind of member a declaration carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum MemberKind {

	/// A method or function signature.
	Method,

	/// A class constructor.
	Constructor,

	/// A property or object-literal member.
	Property,

	/// An enum member.
	EnumMember,
}

/// One member of a declaration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Member {

	/// The member name.
	pub Name:String,

	/// What kind of member it is.
	pub Kind:MemberKind,

	/// The parameters, empty for a non-callable member.
	pub Parameters:Vec<Parameter>,

	/// The return type, the property type, or the enum initialiser text.
	pub Type:Option<String>,

	/// Whether the member is marked optional.
	pub Optional:bool,

	/// Whether the member is marked static.
	pub Static:bool,

	/// Whether the member is declared here or inherited.
	pub Coverage:Coverage,

	/// The member's source span and digest.
	pub Evidence:Evidence,
}

/// One top-level declaration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Declaration {

	/// What kind of declaration it is.
	pub Kind:Kind,

	/// The declared name.
	pub Name:String,

	/// Direct heritage names, in declaration order.
	pub Heritage:Vec<String>,

	/// The aliased type text, for a type alias. `None` otherwise.
	pub Target:Option<String>,

	/// The members carried by the declaration.
	pub Members:Vec<Member>,

	/// The declaration's source span and digest.
	pub Evidence:Evidence,
}

/// One `createProxyIdentifier<Shape>('Name')` binding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Proxy {

	/// The object binding the proxy, when it sits in an object literal.
	pub Context:String,

	/// The object property name holding the proxy.
	pub Property:String,

	/// The proxy identifier name.
	pub Proxy:String,

	/// The proxy shape type argument.
	pub Shape:String,

	/// The proxy call's source span and digest.
	pub Evidence:Evidence,
}

/// One imported module and the names taken from it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Import {

	/// The module specifier string.
	pub Specifier:String,

	/// The imported names; defaults are `default:<name>` and namespaces
	/// `*:<name>`.
	pub Names:Vec<String>,

	/// Whether the import is type-only.
	pub TypeOnly:bool,
}

/// Everything one module declares.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Report {

	/// The report schema name.
	pub Schema:String,

	/// The source revision the report belongs to.
	pub Revision:String,

	/// What the report observed.
	pub Status:String,

	/// The module path as the source named it.
	pub Path:String,

	/// The language name (`typescript` or `javascript`).
	pub Language:String,

	/// SHA-256 of the whole module text.
	pub SourceSha256:String,

	/// The top-level declarations found.
	pub Declarations:Vec<Declaration>,

	/// The `createProxyIdentifier` bindings found.
	pub Proxies:Vec<Proxy>,

	/// The module imports found.
	pub Imports:Vec<Import>,

	/// The exported names found.
	pub Exports:Vec<String>,

	/// What could not be resolved, named rather than described.
	pub Unresolved:Vec<String>,

	/// Open obligations the report does not resolve.
	pub Demands:Vec<String>,
}

/// A file a corpus scan did not report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Skip {

	/// The path the source named.
	pub Path:String,

	/// Why the file was not reported.
	pub Reason:String,
}

/// Every module a corpus scan reported, and every file it did not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Corpus {

	/// Where the bytes came from, as the source names itself.
	pub Origin:String,

	/// The source revision the corpus belongs to.
	pub Revision:String,

	/// The modules reported.
	pub Modules:Vec<Report>,

	/// Files that could not be read or parsed, with reasons.
	pub Skipped:Vec<Skip>,

	/// Files that are not source at all, counted by extension. A `.json` is
	/// not a module that failed; keeping it out of `Skipped` is what lets that
	/// list mean "these modules could not be read".
	pub Ignored:BBTreeMap<String, usize>,

	/// Open obligations the corpus does not resolve.
	pub Demands:Vec<String>,
}

impl Corpus {

	/// The number of declarations the scan observed.
	pub fn Declarations(&self) -> usize {
		self.Modules.iter().map(|Each| Each.Declarations.len()).sum()
	}

	/// The number of proxy bindings the scan observed.
	pub fn Proxies(&self) -> usize {
		self.Modules.iter().map(|Each| Each.Proxies.len()).sum()
	}
}

/// The text, its identity, and the offsets evidence is measured in.
struct Sheet<'a> {

	Text:&'a str,

	Path:&'a str,

	Revision:&'a str,

	Digest:String,
}

impl Sheet<'_> {

	/// The evidence for one span of this sheet.
	fn Record(&self, Span:Span) -> Evidence {
		Evidence {
			EndByte:Span.end,

			EndLine:LineOf(self.Text, Span.end),

			Path:self.Path.to_string(),

			Revision:self.Revision.to_string(),

			SourceSha256:self.Digest.clone(),

			SpanSha256:Hash(Slice(self.Text, Span).as_bytes()),

			StartByte:Span.start,

			StartLine:LineOf(self.Text, Span.start),
		}
	}
}

/// A declaration node, however the statement wraps it.
enum Node<'a, 'b> {

	Interface(&'b TSInterfaceDeclaration<'a>),

	Class(&'b Class<'a>),

	Enum(&'b TSEnumDeclaration<'a>),

	Alias(&'b TSTypeAliasDeclaration<'a>),
}

/// Read one source module and answer what it declares.
///
/// # Errors
///
/// Returns an error for an unsupported extension, for any parse diagnostic, or
/// for a top-level interface or class declared twice in the same file.
pub fn Fn(Text:&str, Path:&str, Revision:&str) -> Result<Report, String> {

	let Language = LanguageOf(Path)?;

	let Allocator = Allocator::default();

	let Parsed = Parser::new(&Allocator, Text, Language).parse();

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
					Some(Id) => {
						let Name = Id.name.as_str();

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

		SourceSha256:Sheet.Digest.clone(),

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
					Some(Id) => {
						let Name = Id.name.to_string();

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

/// Where a corpus's bytes come from.
///
/// Oracle observes; the source acquires. Keeping the two apart is what makes a
/// revision in the evidence mean anything: a source that reads a working tree
/// cannot honestly claim a commit, and a source that reads a commit cannot see
/// an uncommitted edit. `Fn` takes text and never asks where it came from.
pub trait Source {

	/// The revision every path and every byte in this source belongs to.
	fn Revision(&self) -> &str;

	/// Where the bytes came from, as this source names itself.
	fn Origin(&self) -> String;

	/// Every module path this source exposes, sorted.
	///
	/// Sorted, because directory traversal order is not a canonical identity: a
	/// corpus that varied with the filesystem would make a record's position
	/// depend on the machine that produced it.
	///
	/// # Errors
	///
	/// Returns an error when the source cannot enumerate its paths.
	fn Paths(&self) -> Result<Vec<String>, String>;

	/// The exact bytes at one path.
	///
	/// # Errors
	///
	/// Returns an error when the path cannot be read from the source.
	fn Read(&self, Path:&str) -> Result<String, String>;
}

/// A working tree, labelled with a revision the caller asserts.
///
/// The label is a claim, not a proof: it is truthful only when the tree is
/// checked out at that revision with no uncommitted edits. A caller that needs
/// the pin to be a fact acquires the bytes from Git and supplies its own
/// `Source`; this type exists so a developer scan can still be labelled.
pub struct Working {

	/// The working-tree root.
	pub Root:PathBuf,

	/// The revision label the caller asserts.
	pub Label:String,
}

impl Source for Working {

	fn Revision(&self) -> &str { &self.Label }

	fn Origin(&self) -> String { self.Root.display().to_string() }

	fn Paths(&self) -> Result<Vec<String>, String> {
		let mut Out:Vec<String> = Vec::new();

		let Walk = WalkDir::new(&self.Root).into_iter().filter_entry(|Each| {
			match Each.file_type().is_dir() {
				true => {
					match Each.file_name().to_str() {
						Some(Name) => {
							!crate::Runtime::Walk::Skip::Build(&Name)

								&& !crate::Runtime::Walk::Skip::Cache(&Name)
						},

						None => true,
					}
				},

				false => true,
			}
		});

		for Each in Walk {
			let Entry = M!(Take_Ok(Each, It, Cause, {
				return Err(Cause.to_string());
			}));

			match Entry.file_type().is_file() {
				true => {},

				false => {
					continue;
				},
			}

			let Relative = match Entry.path().strip_prefix(&self.Root) {
				Ok(It) => It.display().to_string().replace('\\', "/"),

				Err(_) => Entry.path().display().to_string(),
			};

			Out.push(Relative);
		}

		Out.sort();

		Ok(Out)
	}

	fn Read(&self, Path:&str) -> Result<String, String> {
		match std::fs::read_to_string(self.Root.join(Path)) {
			Ok(It) => Ok(It),

			Err(Cause) => Err(Cause.to_string()),
		}
	}
}

/// A pinned commit: these bytes belong to that revision because Git says so.
///
/// This is the source that turns a revision in the evidence from a claim into a
/// fact. `Working` exists for a developer scan; `Git` exists for a
/// construction, where reading whatever happens to be on disk would make the
/// observation depend on state the pin does not name.
pub struct Git {

	Repository:git2::Repository,

	Revision:String,

	Tree:git2::Oid,
}

impl Git {

	/// Open one commit. The revision must be a full commit ID present here.
	///
	/// # Errors
	///
	/// Returns an error when `Revision` is not a 40-character hex ID, when
	/// `Root` is not a Git repository, when the commit is absent, or when its
	/// tree cannot be read.
	pub fn Open(Root:&Path, Revision:&str) -> Result<Self, String> {
		match Revision.len() == 40
			&& Revision.bytes().all(|Byte| Byte.is_ascii_hexdigit())

		{
			true => {},

			false => {
				return Err("a full 40-character commit ID is required".into());
			},
		}

		let Repository =
			M!(Take_Ok(git2::Repository::open(Root), It, Cause, {
				return Err(format!("{}: {}", Root.display(), Cause));
			}));

		let Oid = M!(Take_Ok(git2::Oid::from_str(Revision), It, Cause, {
			return Err(Cause.to_string());
		}));

		let Commit = M!(Take_Ok(Repository.find_commit(Oid), It, Cause, {
			return Err(format!(
				"{}: the pin is not in this repository: {}",

				Revision, Cause
			));
		}));

		let Tree = M!(Take_Ok(Commit.tree(), It, Cause, {
			return Err(Cause.to_string());
		}));

		let TreeID = Tree.id();

		// `Commit` and `Tree` both borrow the repository, so both are released
		// before it moves into the source.
		drop(Tree);

		drop(Commit);

		Ok(Self {
			Repository,

			Revision:Revision.to_ascii_lowercase(),

			Tree:TreeID,
		})
	}
}

impl Source for Git {

	fn Revision(&self) -> &str { &self.Revision }

	fn Origin(&self) -> String {
		format!("{}@{}", self.Repository.path().display(), self.Revision)
	}

	fn Paths(&self) -> Result<Vec<String>, String> {
		let Tree =
			M!(Take_Ok(self.Repository.find_tree(self.Tree), It, Cause, {
				return Err(Cause.to_string());
			}));

		let mut Out:Vec<String> = Vec::new();

		Collect(&self.Repository, &Tree, "", &mut Out)?;

		Out.sort();

		Ok(Out)
	}

	fn Read(&self, Path:&str) -> Result<String, String> {
		let Tree =
			M!(Take_Ok(self.Repository.find_tree(self.Tree), It, Cause, {
				return Err(Cause.to_string());
			}));

		let Entry = M!(Take_Ok(
			Tree.get_path(std::path::Path::new(Path)),

			It,

			Cause,

			{
				return Err(format!("{}: {}", Path, Cause));
			}
		));

		match Entry.filemode() {
			0o100644 | 0o100755 => {},

			Other => {
				return Err(format!(
					"{}: mode {:o} is not an ordinary Git blob",

					Path, Other
				));
			},
		}

		let Blob =
			M!(Take_Ok(self.Repository.find_blob(Entry.id()), It, Cause, {
				return Err(Cause.to_string());
			}));

		match String::from_utf8(Blob.content().to_vec()) {
			Ok(It) => Ok(It),

			Err(Cause) => Err(format!("{}: {}", Path, Cause)),
		}
	}
}

/// Collect every blob path in a tree, recursively.
fn Collect(
	Repository:&git2::Repository,

	Tree:&git2::Tree,

	Prefix:&str,

	Into:&mut Vec<String>,
) -> Result<(), String> {

	for Each in Tree.iter() {
		let Name = M!(Take_Ok(Each.name(), It, Cause, {
			return Err(format!("a tree entry name is not UTF-8: {}", Cause));
		}));

		let Path = match Prefix.is_empty() {
			true => Name.to_string(),

			false => format!("{}/{}", Prefix, Name),
		};

		match Each.kind() {
			Some(git2::ObjectType::Blob) => {
				Into.push(Path);
			},

			Some(git2::ObjectType::Tree) => {
				let Inner =
					M!(Take_Ok(Each.to_object(Repository), It, Cause, {
						return Err(Cause.to_string());
					}));

				let Inner = M!(Take_Ok(Inner.into_tree(), It, _, {
					return Err(format!("{}: not a tree", Path));
				}));

				Collect(Repository, &Inner, &Path, Into)?;
			},

			_ => {},
		}
	}

	Ok(())
}

/// Read every module a source exposes.
pub fn Tree(Source:&dyn Source) -> Corpus {

	let mut Out = Corpus {
		Demands:Vec::new(),

		Ignored:BBTreeMap::new(),

		Modules:Vec::new(),

		Origin:Source.Origin(),

		Revision:Source.Revision().to_string(),

		Skipped:Vec::new(),
	};

	let Paths = M!(Take_Ok(Source.Paths(), It, Cause, {
		Out.Skipped.push(Skip { Path:Out.Origin.clone(), Reason:Cause });

		return Out;
	}));

	// Files are read in bounded chunks, then each chunk is parsed on the
	// pool. The parse is the expensive half (an OXC pass per file) and does
	// not touch the source again, so the reads stay sequential and ordered
	// while the CPU work fans out. Chunks keep memory bounded and the merged
	// module/skip order identical to a sequential pass.
	const Chunk:usize = 64;

	let Revision = Source.Revision().to_string();

	for Group in Paths.chunks(Chunk) {
		let mut Item:Vec<Result<(String, String), Skip>> = Vec::new();

		for Relative in Group {
			// A file this scanner has no language for is counted, not skipped:
			// it never was a module, and listing every `.json` in `Skipped`
			// would bury the modules that genuinely failed to parse.
			match LanguageOf(Relative) {
				Ok(_) => {},

				Err(_) => {
					let Extension = Path::new(Relative)
						.extension()
						.and_then(|Each| Each.to_str())
						.unwrap_or("")
						.to_ascii_lowercase();

					*Out.Ignored.entry(Extension).or_insert(0) += 1;

					continue;
				},
			}

			match Source.Read(Relative) {
				Ok(It) => Item.push(Ok((Relative.clone(), It))),

				Err(Cause) => {
					Item.push(Err(Skip { Path:Relative.clone(), Reason:Cause }))
				},
			}
		}

		let Parsed:Vec<(usize, Result<Report, String>)> = {
			let Tasks:Vec<(usize, &String, &String)> = Item
				.iter()
				.enumerate()
				.filter_map(|(Index, Each)| {
					match Each {
						Ok((Relative, Text)) => Some((Index, Relative, Text)),

						Err(_) => None,
					}
				})
				.collect();

			M!(crate::Runtime::Pool::Each(
				&Tasks,

				|(Index, Relative, Text):&(usize, &String, &String)| -> Result<
					(usize, Result<Report, String>),

					std::convert::Infallible,

				> {
					Ok((
						*Index,
						Fn(Text.as_str(), Relative.as_str(), &Revision),
					))
				},
			)
			|> Default)
		};

		let mut ParsedIter = Parsed.into_iter();

		for Each in Item {
			match Each {
				Err(Skip) => Out.Skipped.push(Skip),

				Ok((Relative, _Text)) => {
					match ParsedIter.next() {
						Some((_, Ok(It))) => Out.Modules.push(It),

						Some((_, Err(Cause))) => {
							Out.Skipped
								.push(Skip { Path:Relative, Reason:Cause })
						},

						None => {
							Out.Skipped.push(Skip {
								Path:Relative,
								Reason:String::from(
									"oracle: a module was not parsed",
								),
							})
						},
					}
				},
			}
		}
	}

	Out.Demands.push(
		"A file that was not reported is in Skipped with its reason, never \
		 omitted"
			.to_string(),
	);

	Out.Demands.push(
		"Declarations answer the surface, not reachability: a declared \
		 operation may never be called"
			.to_string(),
	);

	Out.Demands.push(
		"Do not treat this corpus as a Plan or as a qualification".to_string(),
	);

	Out
}

/// The declaration a statement carries, whether exported or not.
fn NodeOf<'a, 'b>(Each:&'b Statement<'a>) -> Option<Node<'a, 'b>> {

	match Each {
		Statement::TSInterfaceDeclaration(It) => Some(Node::Interface(It)),

		Statement::ClassDeclaration(It) => Some(Node::Class(It)),

		Statement::TSEnumDeclaration(It) => Some(Node::Enum(It)),

		Statement::TSTypeAliasDeclaration(It) => Some(Node::Alias(It)),

		// Upstream exports nearly every declaration, so it arrives wrapped.
		Statement::ExportDeclaration(It) => {
			match &It.declaration {
				AstDeclaration::TSInterfaceDeclaration(Inner) => {
					Some(Node::Interface(Inner))
				},

				AstDeclaration::ClassDeclaration(Inner) => {
					Some(Node::Class(Inner))
				},

				AstDeclaration::TSEnumDeclaration(Inner) => {
					Some(Node::Enum(Inner))
				},

				AstDeclaration::TSTypeAliasDeclaration(Inner) => {
					Some(Node::Alias(Inner))
				},

				_ => None,
			}
		},

		_ => None,
	}
}

/// The variable statement a statement carries, whether exported or not.
fn VariableOf<'a, 'b>(
	Each:&'b Statement<'a>,
) -> Option<&'b VariableDeclaration<'a>> {

	match Each {
		Statement::VariableDeclaration(It) => Some(It),

		Statement::ExportDeclaration(It) => {
			match &It.declaration {
				AstDeclaration::VariableDeclaration(Inner) => Some(Inner),

				_ => None,
			}
		},

		_ => None,
	}
}

/// Record one declaration into the report.
fn Declarations(
	Sheet:&Sheet,

	Report:&mut Report,

	It:Node,

	Interfaces:&[(&str, &TSInterfaceDeclaration)],

	Classes:&[(&str, &Class)],
) {

	match It {
		Node::Interface(It) => {
			let Name = It.id.name.to_string();

			let mut Heritage:Vec<String> = Vec::new();

			for Each in &It.extends {
				match &Each.type_name {
					TSTypeName::IdentifierReference(Inner) => {
						Heritage.push(Inner.name.to_string());
					},

					_ => {
						Report.Unresolved.push(format!(
							"{}: heritage clause is qualified",

							Name
						));
					},
				}
			}

			let mut Members:Vec<Member> = Vec::new();

			InterfaceMembers(
				Sheet,

				It,

				Interfaces,

				&mut Members,

				&mut Report.Unresolved,

				0,
			);

			Report.Declarations.push(Declaration {
				Evidence:Sheet.Record(It.span),

				Heritage,

				Kind:Kind::Interface,

				Members,

				Name,

				Target:None,
			});
		},

		Node::Class(It) => {
			let Name = match &It.id {
				Some(Id) => Id.name.to_string(),

				None => "default".to_string(),
			};

			let mut Heritage:Vec<String> = Vec::new();

			match &It.heritage {
				Some(Each) => {
					match &Each.expression {
						Expression::Identifier(Inner) => {
							Heritage.push(Inner.name.to_string());
						},

						_ => {
							Report.Unresolved.push(format!(
								"{}: super class is not an identifier",

								Name
							));
						},
					}
				},

				None => {},
			}

			for Each in &It.implements {
				match &Each.expression {
					TSTypeName::IdentifierReference(Inner) => {
						Heritage.push(Inner.name.to_string());
					},

					_ => {
						Report.Unresolved.push(format!(
							"{}: implemented type is qualified",

							Name
						));
					},
				}
			}

			let mut Members:Vec<Member> = Vec::new();

			ClassMembers(
				Sheet,

				It,

				Classes,

				&mut Members,

				&mut Report.Unresolved,

				0,
			);

			// An `implements` clause is an obligation like `extends`: resolve
			// it against the interfaces in this file, or name it.
			for Each in &It.implements {
				let Base = match &Each.expression {
					TSTypeName::IdentifierReference(Inner) => {
						Inner.name.to_string()
					},

					_ => {
						continue;
					},
				};

				let mut Target:Option<&TSInterfaceDeclaration> = None;

				for (Name, Inner) in Interfaces {
					match *Name == Base.as_str() {
						true => {
							Target = Some(*Inner);
						},

						false => {},
					}
				}

				match Target {
					Some(Interface) => {
						let Before = Members.len();

						InterfaceMembers(
							Sheet,

							Interface,

							Interfaces,

							&mut Members,

							&mut Report.Unresolved,

							0,
						);

						for Each in Members.iter_mut().skip(Before) {
							Each.Coverage = Coverage::Inherited;
						}
					},

					None => {
						Report.Unresolved.push(format!(
							"heritage {} not declared in this file",

							Base
						));
					},
				}
			}

			Report.Declarations.push(Declaration {
				Evidence:Sheet.Record(It.span),

				Heritage,

				Kind:Kind::Class,

				Members,

				Name,

				Target:None,
			});
		},

		Node::Enum(It) => {
			Report.Declarations.push(Declaration {
				Evidence:Sheet.Record(It.span),

				Heritage:Vec::new(),

				Kind:Kind::Enum,

				Members:EnumMembers(Sheet, It),

				Name:It.id.name.to_string(),

				Target:None,
			});
		},

		Node::Alias(It) => {
			Report.Declarations.push(Declaration {
				Evidence:Sheet.Record(It.span),

				Heritage:Vec::new(),

				Kind:Kind::TypeAlias,

				Members:Vec::new(),

				Name:It.id.name.to_string(),

				Target:Some(
					Slice(Sheet.Text, It.type_annotation.span()).to_string(),
				),
			});
		},
	}
}

/// Record every object-literal binding in a variable statement.
fn Variables(Sheet:&Sheet, Report:&mut Report, Statement:&VariableDeclaration) {

	for Each in &Statement.declarations {
		let Name = match &Each.id {
			BindingPattern::BindingIdentifier(It) => It.name.to_string(),

			_ => {
				continue;
			},
		};

		let Object = match &Each.init {
			Some(Expression::ObjectExpression(It)) => It,

			_ => {
				continue;
			},
		};

		let mut Members:Vec<Member> = Vec::new();

		for Property in &Object.properties {
			match ProxyOf(Sheet, Property, &Name) {
				Some(It) => {
					Report.Proxies.push(It);
				},

				None => {},
			}

			let Entry = match Property {
				ObjectPropertyKind::ObjectProperty(It) => It,

				_ => {
					continue;
				},
			};

			let Key = match &Entry.key {
				PropertyKey::StaticIdentifier(It) => It.name.to_string(),

				_ => {
					continue;
				},
			};

			Members.push(Member {
				Coverage:Coverage::Declared,

				Evidence:Sheet.Record(Entry.span),

				Kind:MemberKind::Property,

				Name:Key,

				Optional:false,

				Parameters:Vec::new(),

				Static:false,

				Type:None,
			});
		}

		Report.Declarations.push(Declaration {
			Evidence:Sheet.Record(Each.span),

			Heritage:Vec::new(),

			Kind:Kind::Variable,

			Members,

			Name,

			Target:None,
		});
	}
}

/// Read one object property as a proxy binding, when it is one.
fn ProxyOf(
	Sheet:&Sheet,

	Property:&ObjectPropertyKind,

	Context:&str,
) -> Option<Proxy> {

	let Entry = match Property {
		ObjectPropertyKind::ObjectProperty(It) => It,

		_ => {
			return None;
		},
	};

	let PropertyName = match &Entry.key {
		PropertyKey::StaticIdentifier(It) => It.name.to_string(),

		_ => {
			return None;
		},
	};

	let Call = match &Entry.value {
		Expression::CallExpression(It) => It,

		_ => {
			return None;
		},
	};

	let Callee = match &Call.callee {
		Expression::Identifier(It) => It.name.as_str(),

		_ => {
			return None;
		},
	};

	match Callee == Store::Vocabulary::Mechanism::Create_Proxy_Identifier {
		true => {},

		false => {
			return None;
		},
	}

	let Proxy = match Call.arguments.first() {
		Some(Argument::StringLiteral(It)) => {
			It.value.as_str().unwrap_or("").to_string()
		},

		_ => {
			return None;
		},
	};

	let Shape = match &Call.type_arguments {
		Some(It) => {
			match It.params.first() {
				Some(TSType::TSTypeReference(Inner)) => {
					match &Inner.type_name {
						TSTypeName::IdentifierReference(Leaf) => {
							Leaf.name.to_string()
						},

						_ => {
							return None;
						},
					}
				},

				_ => {
					return None;
				},
			}
		},

		None => {
			return None;
		},
	};

	Some(Proxy {
		Context:Context.to_string(),

		Evidence:Sheet.Record(Entry.span),

		Property:PropertyName,

		Proxy,

		Shape,
	})
}

/// Collect an interface's members, then its same-file bases' members.
fn InterfaceMembers(
	Sheet:&Sheet,

	Interface:&TSInterfaceDeclaration,

	Declared:&[(&str, &TSInterfaceDeclaration)],

	Members:&mut Vec<Member>,

	Unresolved:&mut Vec<String>,

	Depth:u32,
) {

	for Each in &Interface.body.body {
		match Each {
			TSSignature::TSMethodSignature(It) => {
				let Name = match &It.key {
					PropertyKey::StaticIdentifier(Inner) => {
						Inner.name.to_string()
					},

					_ => {
						continue;
					},
				};

				Members.push(Member {
					Coverage:Coverage::Declared,

					Evidence:Sheet.Record(It.span),

					Kind:MemberKind::Method,

					Name,

					Optional:It.optional,

					Parameters:Parameters(Sheet, &It.params),

					Static:false,

					Type:It.return_type.as_ref().map(|Each| {
						Slice(Sheet.Text, Each.type_annotation.span())
							.to_string()
					}),
				});
			},

			TSSignature::TSPropertySignature(It) => {
				Members.push(Property(Sheet, It));
			},

			_ => {},
		}
	}

	for Each in &Interface.extends {
		let Base = match &Each.type_name {
			TSTypeName::IdentifierReference(It) => It.name.to_string(),

			_ => {
				continue;
			},
		};

		match Depth >= 8 {
			true => {
				Unresolved
					.push(format!("heritage depth limit reached at {}", Base));

				continue;
			},

			false => {},
		}

		let mut Target:Option<&TSInterfaceDeclaration> = None;

		for (Name, Inner) in Declared {
			match *Name == Base.as_str() {
				true => {
					Target = Some(*Inner);
				},

				false => {},
			}
		}

		match Target {
			Some(It) => {
				let Before = Members.len();

				InterfaceMembers(
					Sheet,

					It,

					Declared,

					Members,

					Unresolved,

					Depth + 1,
				);

				for Each in Members.iter_mut().skip(Before) {
					Each.Coverage = Coverage::Inherited;
				}
			},

			None => {
				Unresolved.push(format!(
					"heritage {} not declared in this file",

					Base
				));
			},
		}
	}
}

/// Collect a class's members, then its same-file bases' members.
fn ClassMembers(
	Sheet:&Sheet,

	Class:&Class,

	Declared:&[(&str, &Class)],

	Members:&mut Vec<Member>,

	Unresolved:&mut Vec<String>,

	Depth:u32,
) {

	for Each in &Class.body.body {
		match Each {
			ClassElement::MethodDefinition(It) => {
				let Name = match &It.key {
					PropertyKey::StaticIdentifier(Inner) => {
						Inner.name.to_string()
					},

					_ => {
						Unresolved.push(
							"class method with a computed name".to_string(),
						);

						continue;
					},
				};

				let Kind = match It.kind {
					MethodDefinitionKind::Constructor => {
						MemberKind::Constructor
					},

					_ => MemberKind::Method,
				};

				Members.push(Member {
					Coverage:Coverage::Declared,

					Evidence:Sheet.Record(It.span),

					Kind,

					Name,

					Optional:It.optional,

					Parameters:Parameters(Sheet, &It.value.params),

					Static:It.r#static,

					Type:It.value.return_type.as_ref().map(|Each| {
						Slice(Sheet.Text, Each.type_annotation.span())
							.to_string()
					}),
				});
			},

			ClassElement::PropertyDefinition(It) => {
				let Name = match &It.key {
					PropertyKey::StaticIdentifier(Inner) => {
						Inner.name.to_string()
					},

					_ => {
						Unresolved.push(
							"class property with a computed name".to_string(),
						);

						continue;
					},
				};

				Members.push(Member {
					Coverage:Coverage::Declared,

					Evidence:Sheet.Record(It.span),

					Kind:MemberKind::Property,

					Name,

					Optional:It.optional,

					Parameters:Vec::new(),

					Static:It.r#static,

					Type:It.type_annotation.as_ref().map(|Each| {
						Slice(Sheet.Text, Each.type_annotation.span())
							.to_string()
					}),
				});
			},

			_ => {},
		}
	}

	match Depth >= 8 {
		true => {
			return;
		},

		false => {},
	}

	let Base = match &Class.heritage {
		Some(Each) => {
			match &Each.expression {
				Expression::Identifier(Inner) => Inner.name.to_string(),

				_ => {
					return;
				},
			}
		},

		None => {
			return;
		},
	};

	let mut Target:Option<&Class> = None;

	for (Name, Inner) in Declared {
		match *Name == Base.as_str() {
			true => {
				Target = Some(*Inner);
			},

			false => {},
		}
	}

	match Target {
		Some(It) => {
			let Before = Members.len();

			ClassMembers(Sheet, It, Declared, Members, Unresolved, Depth + 1);

			for Each in Members.iter_mut().skip(Before) {
				Each.Coverage = Coverage::Inherited;
			}
		},

		None => {
			Unresolved
				.push(format!("heritage {} not declared in this file", Base));
		},
	}
}

/// Collect an enum's members.
fn EnumMembers(Sheet:&Sheet, Enum:&TSEnumDeclaration) -> Vec<Member> {

	let mut Members:Vec<Member> = Vec::new();

	for Each in &Enum.body.members {
		let Name = match &Each.id {
			TSEnumMemberName::Identifier(It) => It.name.to_string(),

			TSEnumMemberName::String(It) => {
				It.value.as_str().unwrap_or("").to_string()
			},

			_ => {
				continue;
			},
		};

		Members.push(Member {
			Coverage:Coverage::Declared,

			Evidence:Sheet.Record(Each.span),

			Kind:MemberKind::EnumMember,

			Name,

			Optional:false,

			Parameters:Vec::new(),

			Static:false,

			Type:Each
				.initializer
				.as_ref()
				.map(|It| Slice(Sheet.Text, It.span()).to_string()),
		});
	}

	Members
}

/// One interface property signature as a member.
fn Property(Sheet:&Sheet, Signature:&TSPropertySignature) -> Member {

	let Name = match &Signature.key {
		PropertyKey::StaticIdentifier(It) => It.name.to_string(),

		_ => Slice(Sheet.Text, Signature.key.span()).to_string(),
	};

	Member {
		Coverage:Coverage::Declared,

		Evidence:Sheet.Record(Signature.span),

		Kind:MemberKind::Property,

		Name,

		Optional:Signature.optional,

		Parameters:Vec::new(),

		Static:false,

		Type:Signature.type_annotation.as_ref().map(|Each| {
			Slice(Sheet.Text, Each.type_annotation.span()).to_string()
		}),
	}
}

/// Every parameter of a callable, rest included.
fn Parameters(Sheet:&Sheet, Params:&FormalParameters) -> Vec<Parameter> {

	let mut Out:Vec<Parameter> = Vec::new();

	for Each in &Params.items {
		Out.push(Parameter {
			Default:Each
				.initializer
				.as_ref()
				.map(|It| Slice(Sheet.Text, It.span()).to_string()),

			Name:PatternName(Sheet.Text, &Each.pattern),

			Optional:Each.optional,

			Rest:false,

			Type:Each.type_annotation.as_ref().map(|It| {
				Slice(Sheet.Text, It.type_annotation.span()).to_string()
			}),
		});
	}

	match &Params.rest {
		Some(It) => {
			Out.push(Parameter {
				Default:None,

				Name:Slice(Sheet.Text, It.rest.span()).to_string(),

				Optional:false,

				Rest:true,

				Type:It.type_annotation.as_ref().map(|Each| {
					Slice(Sheet.Text, Each.type_annotation.span()).to_string()
				}),
			});
		},

		None => {},
	}

	Out
}

/// One import declaration as a module edge.
fn ImportOf(Statement:&ImportDeclaration) -> Import {

	let mut Names:Vec<String> = Vec::new();

	match &Statement.specifiers {
		Some(It) => {
			for Each in It {
				match Each {
					ImportDeclarationSpecifier::ImportSpecifier(Inner) => {
						Names.push(NameOfExport(&Inner.imported));
					},

					ImportDeclarationSpecifier::ImportDefaultSpecifier(
						Inner,
					) => {
						Names.push(format!("default:{}", Inner.local.name));
					},

					ImportDeclarationSpecifier::ImportNamespaceSpecifier(
						Inner,
					) => {
						Names.push(format!("*:{}", Inner.local.name));
					},
				}
			}
		},

		None => {},
	}

	let TypeOnly = match Statement.import_kind {
		ImportOrExportKind::Type => true,

		_ => false,
	};

	Import {
		Names,

		Specifier:Statement.source.value.as_str().unwrap_or("").to_string(),

		TypeOnly,
	}
}

/// The text of an export or import name.
fn NameOfExport(Name:&ModuleExportName) -> String {

	match Name {
		ModuleExportName::IdentifierName(It) => It.name.to_string(),

		ModuleExportName::IdentifierReference(It) => It.name.to_string(),

		ModuleExportName::StringLiteral(It) => {
			It.value.as_str().unwrap_or("").to_string()
		},
	}
}

/// The source type a path's extension names, or a refusal.
fn LanguageOf(FilePath:&str) -> Result<SourceType, String> {

	let Extension = Path::new(FilePath)
		.extension()
		.and_then(|Each| Each.to_str())
		.unwrap_or("");

	match Extension {
		"ts" | "mts" | "cts" => Ok(SourceType::ts()),

		"tsx" => Ok(SourceType::tsx()),

		"js" | "mjs" | "cjs" => Ok(SourceType::unambiguous()),

		"jsx" => Ok(SourceType::jsx()),

		_ => Err(format!("{}: unsupported extension", FilePath)),
	}
}

/// The language name a report carries.
fn LanguageName(FilePath:&str) -> String {

	let Extension = Path::new(FilePath)
		.extension()
		.and_then(|Each| Each.to_str())
		.unwrap_or("");

	match Extension {
		"ts" | "mts" | "cts" | "tsx" => "typescript".to_string(),

		_ => "javascript".to_string(),
	}
}

/// A binding pattern's name, or its source text when it is not an identifier.
fn PatternName(Text:&str, Pattern:&BindingPattern) -> String {

	match Pattern {
		BindingPattern::BindingIdentifier(It) => It.name.to_string(),

		_ => Slice(Text, Pattern.span()).to_string(),
	}
}

/// The exact bytes of a span, empty when the span is not on a boundary.
fn Slice<'a>(Text:&'a str, Span:Span) -> &'a str {

	M!(Take_Some_Or(Text.get(Span.start as usize..Span.end as usize), It, ""))
}

/// The one-based line a byte offset falls on.
fn LineOf(Text:&str, At:u32) -> u32 {

	let Index = (At as usize).min(Text.len());

	let mut Line = 1u32;

	for Each in Text.as_bytes()[..Index].iter() {
		match *Each {
			b'\n' => {
				Line += 1;
			},

			_ => {},
		}
	}

	Line
}

/// The lowercase hex SHA-256 of these bytes.
fn Hash(Bytes:&[u8]) -> String {

	let mut Hasher = Sha256::new();

	Hasher.update(Bytes);

	hex::encode(Hasher.finalize())
}

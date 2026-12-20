//! # Query::Demand: one upstream-authoritative development query
//!
//! ## Contract
//!
//! - `Session::Open(Editor, Revision) -> Result<Self>`: opens the pinned
//!   upstream repository; nothing is read from the tree until a demand asks.
//! - `Session::Read(&self, Locator) -> Result<String>`: reads one pinned blob
//!   under `src/` ending in `.ts`.
//! - `Session::Evaluate(&self, Request, Name) -> Result<Reply>`: answers one
//!   named demand by lowering its type through `Derive::Editor::Extract::Fn`
//!   inside a tracked Salsa function.
//! - `Load(Path) -> Result<Request>`: reads a `Require` TOML document from
//!   disk.
//! - `MUST` run lowering inside a tracked Salsa function so a second demand
//!   over the same source does not re-extract it (mechanism:
//!   `#[salsa::tracked]` `Lower` and `SourceInput`).
//! - `MUST` reply with status `Candidate` (mechanism: `Reply` construction).
//! - Refuses a revision that is not a full 40-hex commit ID or is absent from
//!   the repository, a locator outside `src/`, containing `..`, a backslash, a
//!   colon, an empty segment or not ending in `.ts`, a non-ordinary blob, a
//!   blob above 8 MB, a module carrying an import, and a missing, ambiguous,
//!   inherited or unlowered required type or member (mechanism: `match` and
//!   `Result`).
//! - Refuses an unsupported Require version, missing Element, unknown demand,
//!   or a demand whose family, source or representation this pilot does not
//!   implement (mechanism: `match` and `Result`).
//!
//! ## Limits
//!
//! - Does not resolve the import closure; a module carrying an import is
//!   refused.
//! - Does not qualify the lowering; the reply's status is `Candidate`.
//! - Does not accept a revision from the Element's own query; the root and pin
//!   come from trusted construction configuration.
//!
//! Because: an Element should store the question it needs answered, not a
//! second implementation of how to answer it.
//!
//! Cohesive mechanism: `Request`, `Demand`, `Reply`, `Session`, `Load` and the
//! `Result` alias form one upstream-demand evaluation; splitting the stored
//! schema from the session that answers it would separate one contract.
//!
//! Implementation detail: `Refused`, `Lower`, `SourceInput`, `Lowered` and
//! `NoImports` are private to the session; filesystem and Git I/O happen
//! outside the tracked functions, and the interned input is created once per
//! (scope, type) pair.

use std::{
	cell::RefCell,
	path::{Component, Path},
};

use bbtree::unsync::BBTreeMap;

use git2::{Oid, Repository};

use serde::{Deserialize, Serialize};

use crate::Derive::Editor::{Extract, Parse, Project::Projection};

/// A refusal reason, not an error chain.
pub type Result<T> = std::result::Result<T, String>;

/// One Element's stored construction questions.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {

	/// The Require document version; only `1` is accepted.
	pub Version:u32,

	/// The Element that owns the stored questions.
	pub Element:String,

	/// Named demands, keyed by demand name.
	pub Query:BBTreeMap<String, Demand>,
}

/// One named question.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Demand {

	/// The demand family; this pilot answers `Type.Resolve`.
	pub Family:String,

	/// The upstream source name; this pilot answers `VSCode`.
	pub Source:String,

	/// The tree locator of the source file, under `src/`.
	pub Scope:String,

	/// The type name to lower.
	pub Type:String,

	/// The projection representation; this pilot answers `Project::Schema`.
	pub Representation:String,

	/// Member names that must be lowered in the type.
	pub Required:Vec<String>,
}

/// One answered question.
#[derive(Debug, Serialize)]
pub struct Reply {

	/// The reply schema identifier, `Land.Development.QueryReply/0`.
	pub Schema:&'static str,

	/// The reply status, `Candidate` for a lowering.
	pub Status:&'static str,

	/// The Element named by the Require document.
	pub Element:String,

	/// The name of the demand being answered.
	pub Demand:String,

	/// The pinned upstream commit ID, lowercased.
	pub Revision:String,

	/// The lowered behavioral projection.
	pub Projection:Projection,
}

/// One pinned upstream repository and its memoized lowerings.
pub struct Session {

	/// The opened upstream repository.
	Repository:Repository,

	/// The validated pinned commit.
	Revision:Oid,

	/// The Salsa database that memoises lowerings.
	Store:Store::Query::Database::Store,

	/// The interned source inputs, keyed by `(scope, type)`.
	Inputs:RefCell<BBTreeMap<(String, String), SourceInput>>,
}

/// The interned source one lowering reads.
#[salsa::input]
struct SourceInput {

	/// The repository-relative locator of the source file.
	Locator:String,

	/// The pinned commit ID the blob is read at.
	Revision:String,

	/// The demanded type name.
	Symbol:String,

	/// The source text of the blob.
	Text:String,
}

/// The tracked result: a projection, or the reason it was refused.
///
/// Salsa memoises a value, so the fallible outcome is carried inside one
/// serialisable envelope rather than in the tracked signature. A tracked
/// function returning `Result` would have to prove `Update` for the error type;
/// the envelope keeps the refusal reason without that constraint.
#[derive(Serialize, Deserialize)]
enum Lowered {

	/// A lowered projection serialised as JSON.
	Projection(Projection),

	/// A refusal reason serialised as JSON.
	Refused(String),
}

/// Serialise a refusal so the tracked function can carry it.
fn Refused(Reason:String) -> String {

	M!(Take_Ok_Or(
		serde_json::to_string(&Lowered::Refused(Reason)),

		It,

		Cause,

		format!("{{\"Refused\":\"{}\"}}", Cause)
	))
}

/// Lower one pinned source into a behavioral projection.
#[salsa::tracked]
fn Lower(
	Database:&dyn Store::Query::Database::DB,

	Input:SourceInput,
) -> String {

	let Text = Input.Text(Database);

	let Locator = Input.Locator(Database);

	let Revision = Input.Revision(Database);

	let Symbol = Input.Symbol(Database);

	match Parse::Fn(&Text, &Locator, NoImports) {
		Ok(_) => {},

		Err(Cause) => {
			return Refused(Cause.join("; "));
		},
	}

	let Projection = match Extract::Fn(&Extract::Request {
		Known:&[],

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

	// `Extract::Fn` stamps the projection's own fingerprint, so there is no
	// second hashing pass here: one kernel, one identity.
	M!(Take_Ok_Or(
		serde_json::to_string(&Lowered::Projection(Projection)),

		It,

		Cause,

		Refused(Cause.to_string())
	))
}

impl Session {

	/// Open the pinned repository. Nothing is read until a demand asks.
	///
	/// # Errors
	///
	/// Returns an error when `Revision` is not a 40-character hex commit ID,
	/// the repository cannot be opened, or the commit is not in the repository.
	pub fn Open(Editor:&Path, Revision:&str) -> Result<Self> {
		match Revision.len() == 40
			&& Revision.bytes().all(|Byte| Byte.is_ascii_hexdigit())

		{
			true => {},

			false => {
				return Err("a full upstream commit ID is required".into());
			},
		}

		let Revision = M!(Take_Ok(Oid::from_str(Revision), It, Cause, {
			return Err(Cause.to_string());
		}));

		let Repository = M!(Take_Ok(Repository::open(Editor), It, Cause, {
			return Err(format!("{}: {}", Editor.display(), Cause));
		}));

		match Repository.find_commit(Revision) {
			Ok(_) => {},

			Err(Cause) => {
				return Err(format!(
					"{}: the pin is not in this repository: {}",

					Revision, Cause
				));
			},
		}

		Ok(Self {
			Inputs:RefCell::new(BBTreeMap::new()),

			Repository,

			Revision,

			Store:Default::default(),
		})
	}

	/// Read one pinned blob by its tree locator.
	///
	/// # Errors
	///
	/// Returns an error for an unsupported locator, a missing commit, tree,
	/// entry or blob, a non-ordinary file mode, a blob above 8 MB, or non-UTF-8
	/// content.
	pub fn Read(&self, Locator:&str) -> Result<String> {
		match Locator.is_empty()

			|| Locator.contains('\\')

			|| Locator.contains(':')

			|| Locator.split('/').any(|Segment| {
				Segment.is_empty() || Segment == "." || Segment == ".."
			})

			|| !Path::new(Locator)
				.components()
				.all(|Each| matches!(Each, Component::Normal(_)))

			|| !Locator.starts_with("src/")

			|| !Locator.ends_with(".ts")

		{
			true => {
				return Err(format!(
					"unsupported upstream locator: {}",

					Locator
				));
			},

			false => {},
		}

		let Commit = M!(Take_Ok(
			self.Repository.find_commit(self.Revision),

			It,

			Cause,

			{
				return Err(Cause.to_string());
			}
		));

		let Tree = M!(Take_Ok(Commit.tree(), It, Cause, {
			return Err(Cause.to_string());
		}));

		let Entry =
			M!(Take_Ok(Tree.get_path(Path::new(Locator)), It, Cause, {
				return Err(format!("{}: {}", Locator, Cause));
			}));

		match Entry.filemode() {
			0o100644 | 0o100755 => {},

			Other => {
				return Err(format!(
					"{}: mode {:o} is not an ordinary Git blob",

					Locator, Other
				));
			},
		}

		let Blob =
			M!(Take_Ok(self.Repository.find_blob(Entry.id()), It, Cause, {
				return Err(Cause.to_string());
			}));

		match Blob.size() <= 8 * 1024 * 1024 {
			true => {},

			false => {
				return Err(format!("{} exceeds the pilot budget", Locator));
			},
		}

		match String::from_utf8(Blob.content().to_vec()) {
			Ok(It) => Ok(It),

			Err(Cause) => Err(format!("{}: {}", Locator, Cause)),
		}
	}

	/// Answer one named demand.
	///
	/// # Errors
	///
	/// Returns an error for an unsupported Require version or missing Element,
	/// an unknown or unsupported demand, a missing, ambiguous or inherited
	/// required type, an unlowered required member, or a refused lowering.
	pub fn Evaluate(&self, Request:&Request, Name:&str) -> Result<Reply> {
		match Request.Version == 1 && !Request.Element.is_empty() {
			true => {},

			false => {
				return Err(
					"unsupported Require version or missing Element".into()
				);
			},
		}

		let Demand = M!(Take_Some_Or(Request.Query.get(Name), It, {
			return Err(format!("unknown demand: {}", Name));
		}));

		match Demand.Family == "Type.Resolve"
			&& Demand.Source == "VSCode"
			&& Demand.Representation == crate::Derive::Editor::Project::Schema
			&& !Demand.Required.is_empty()

			&& !Demand.Type.is_empty()

		{
			true => {},

			false => {
				return Err(format!(
					"unsupported demand: this pilot answers Type.Resolve over \
					 VSCode at {}",
					crate::Derive::Editor::Project::Schema
				));
			},
		}

		let Revision = self.Revision.to_string();

		let Key = (Demand.Scope.clone(), Demand.Type.clone());

		let Existing = self.Inputs.borrow().get(&Key).copied();

		let Input = M!(Take_Some_Or(Existing, It, {
			let Text = self.Read(&Demand.Scope)?;

			let Interned = SourceInput::new(
				&self.Store,

				Demand.Scope.clone(),

				Revision.clone(),

				Demand.Type.clone(),

				Text,
			);

			self.Inputs.borrow_mut().insert(Key, Interned);

			Interned
		}));

		let Decoded:Lowered = M!(Take_Ok(
			serde_json::from_str(&Lower(&self.Store, Input)),

			It,

			Cause,

			{
				return Err(Cause.to_string());
			}
		));

		let Projection:Projection = match Decoded {
			Lowered::Projection(It) => It,

			Lowered::Refused(Reason) => {
				return Err(Reason);
			},
		};

		let Types:Vec<&crate::Derive::Editor::Project::Type> = Projection
			.Module
			.Type
			.iter()
			.filter(|Each| Each.Name == Demand.Type)
			.collect();

		match Types.len() == 1 && Types[0].Extends.is_none() {
			true => {},

			false => {
				return Err(format!(
					"required type `{}` is missing, ambiguous or inherited",

					Demand.Type
				));
			},
		}

		for Each in &Demand.Required {
			let Members:Vec<&crate::Derive::Editor::Project::Operation> = Types
				[0]
			.Operation
			.iter()
			.filter(|Member| &Member.Name == Each)
			.collect();

			match Members.is_empty()

				|| Members.iter().any(|Member| {
					Member.Unsupported.is_some() || Member.Body.is_none()
				}) {
				true => {
					return Err(format!(
						"required member `{}` is not lowered",

						Each
					));
				},

				false => {},
			}
		}

		Ok(Reply {
			Demand:Name.to_owned(),

			Element:Request.Element.clone(),

			Projection,

			Revision,

			Schema:"Land.Development.QueryReply/0",

			Status:"Candidate",
		})
	}
}

/// The pilot's only parse visitor: refuse a module that carries an import.
struct NoImports;

impl Parse::Visit<()> for NoImports {

	fn Fn(
		&self,

		Program:&oxc_ast::ast::Program<'_>,
	) -> std::result::Result<(), Vec<String>> {
		match Program.body.iter().any(|Each| {
			matches!(Each, oxc_ast::ast::Statement::ImportDeclaration(_))
		}) {
			true => {
				Err(vec![
					"the import closure is not resolved by this pilot".into(),
				])
			},

			false => Ok(()),
		}
	}
}

/// Read a `Require` document from disk.
///
/// # Errors
///
/// Returns an error when the file cannot be read, exceeds 64 KB, is not UTF-8,
/// or is not valid TOML.
pub fn Load(Path:&Path) -> Result<Request> {

	let Bytes = M!(Take_Ok(std::fs::read(Path), It, Cause, {
		return Err(format!("{}: {}", Path.display(), Cause));
	}));

	match Bytes.len() <= 64 * 1024 {
		true => {},

		false => {
			return Err(format!(
				"{} exceeds the Require budget",

				Path.display()
			));
		},
	}

	let Text = M!(Take_Ok(std::str::from_utf8(&Bytes), It, Cause, {
		return Err(format!("{}: {}", Path.display(), Cause));
	}));

	match toml::from_str(Text) {
		Ok(It) => Ok(It),

		Err(Cause) => Err(format!("{}: {}", Path.display(), Cause)),
	}
}

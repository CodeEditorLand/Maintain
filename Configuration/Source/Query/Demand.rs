//! # Query::Demand: one upstream-authoritative development query
//!
//! ## What this is
//!
//! A `Session` opens the pinned upstream repository, reads a `Require`
//! document, and answers one named demand by lowering the named type through
//! the existing OXC behavioral extractor. The lowering runs inside a tracked
//! Salsa function, so a second demand over the same source does not re-extract
//! it.
//!
//! ## Why it exists
//!
//! An Element should store the question it needs answered, not a second
//! implementation of how to answer it. This is the evaluator behind that
//! sentence: the Element writes `Require/Editor.toml`, and this turns one entry
//! in it into a projection.
//!
//! The root and the pin come from trusted construction configuration, never
//! from the Element's own query. An Element that could name its own upstream
//! revision could make its obligation depend on whatever it happened to have
//! checked out.
//!
//! ## What it refuses
//!
//! - A revision that is not a full commit ID, or that the repository does not
//!   contain: refused before any read.
//! - A locator outside `src/`, containing `..`, a backslash, a drive letter or
//!   an empty segment: refused, because a tree path is not a filesystem path.
//! - A source entry that is not an ordinary blob, or a blob above 8 MB:
//!   refused.
//! - A demand whose family, source or representation is not the one this pilot
//!   implements: refused rather than reinterpreted.
//! - A required type that is missing, ambiguous or inherited, and a required
//!   member that is absent, unsupported or not lowered: refused. A demand that
//!   returned a partial answer would be worse than one that fails.
//! - A module carrying an import: refused. The import closure is not resolved
//!   by this pilot, and pretending otherwise would invent a type.
//!
//! Implementation detail: filesystem and Git I/O happen outside the tracked
//! functions, and the interned input is created once per (scope, type) pair.
//! The reply's status is `Candidate`: a lowering is not a qualification.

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
	pub Version:u32,

	pub Element:String,

	pub Query:BBTreeMap<String, Demand>,
}

/// One named question.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Demand {
	pub Family:String,

	pub Source:String,

	pub Scope:String,

	pub Type:String,

	pub Representation:String,

	pub Required:Vec<String>,
}

/// One answered question.
#[derive(Debug, Serialize)]
pub struct Reply {
	pub Schema:&'static str,

	pub Status:&'static str,

	pub Element:String,

	pub Demand:String,

	pub Revision:String,

	pub Projection:Projection,
}

/// One pinned upstream repository and its memoized lowerings.
pub struct Session {
	Repository:Repository,

	Revision:Oid,

	Store:Store::Query::Database::Store,

	Inputs:RefCell<BBTreeMap<(String, String), SourceInput>>,
}

/// The interned source one lowering reads.
#[salsa::input]
struct SourceInput {
	Locator:String,

	Revision:String,

	Symbol:String,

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
	Projection(Projection),

	Refused(String),
}

/// Serialise a refusal so the tracked function can carry it.
fn Refused(Reason:String) -> String {
	match serde_json::to_string(&Lowered::Refused(Reason)) {
		Ok(It) => It,

		Err(Cause) => format!("{{\"Refused\":\"{}\"}}", Cause),
	}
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
		Text:&Text,

		Path:&Locator,

		Revision:&Revision,

		Type:&Symbol,

		Known:&[],
	}) {
		Ok(It) => It,

		Err(Cause) => {
			return Refused(Cause.join("; "));
		},
	};

	// `Extract::Fn` stamps the projection's own fingerprint, so there is no
	// second hashing pass here: one kernel, one identity.
	match serde_json::to_string(&Lowered::Projection(Projection)) {
		Ok(It) => It,

		Err(Cause) => Refused(Cause.to_string()),
	}
}

impl Session {
	/// Open the pinned repository. Nothing is read until a demand asks.
	pub fn Open(Editor:&Path, Revision:&str) -> Result<Self> {
		match Revision.len() == 40
			&& Revision.bytes().all(|Byte| Byte.is_ascii_hexdigit())
		{
			true => {},

			false => {
				return Err("a full upstream commit ID is required".into());
			},
		}

		let Revision = match Oid::from_str(Revision) {
			Ok(It) => It,

			Err(Cause) => {
				return Err(Cause.to_string());
			},
		};

		let Repository = match Repository::open(Editor) {
			Ok(It) => It,

			Err(Cause) => {
				return Err(format!("{}: {}", Editor.display(), Cause));
			},
		};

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
			Repository,

			Revision,

			Store:Default::default(),

			Inputs:RefCell::new(BBTreeMap::new()),
		})
	}

	/// Read one pinned blob by its tree locator.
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

		let Commit = match self.Repository.find_commit(self.Revision) {
			Ok(It) => It,

			Err(Cause) => {
				return Err(Cause.to_string());
			},
		};

		let Tree = match Commit.tree() {
			Ok(It) => It,

			Err(Cause) => {
				return Err(Cause.to_string());
			},
		};

		let Entry = match Tree.get_path(Path::new(Locator)) {
			Ok(It) => It,

			Err(Cause) => {
				return Err(format!("{}: {}", Locator, Cause));
			},
		};

		match Entry.filemode() {
			0o100644 | 0o100755 => {},

			Other => {
				return Err(format!(
					"{}: mode {:o} is not an ordinary Git blob",
					Locator, Other
				));
			},
		}

		let Blob = match self.Repository.find_blob(Entry.id()) {
			Ok(It) => It,

			Err(Cause) => {
				return Err(Cause.to_string());
			},
		};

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
	pub fn Evaluate(&self, Request:&Request, Name:&str) -> Result<Reply> {
		match Request.Version == 1 && !Request.Element.is_empty() {
			true => {},

			false => {
				return Err(
					"unsupported Require version or missing Element".into()
				);
			},
		}

		let Demand = match Request.Query.get(Name) {
			Some(It) => It,

			None => {
				return Err(format!("unknown demand: {}", Name));
			},
		};

		match Demand.Family == "Type.Resolve"
			&& Demand.Source == "VSCode"
			&& Demand.Representation == crate::Derive::Editor::Project::SCHEMA
			&& !Demand.Required.is_empty()
			&& !Demand.Type.is_empty()
		{
			true => {},

			false => {
				return Err(format!(
					"unsupported demand: this pilot answers Type.Resolve over \
					 VSCode at {}",
					crate::Derive::Editor::Project::SCHEMA
				));
			},
		}

		let Revision = self.Revision.to_string();

		let Key = (Demand.Scope.clone(), Demand.Type.clone());

		let Existing = self.Inputs.borrow().get(&Key).copied();

		let Input = match Existing {
			Some(It) => It,

			None => {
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
			},
		};

		let Decoded:Lowered =
			match serde_json::from_str(&Lower(&self.Store, Input)) {
				Ok(It) => It,

				Err(Cause) => {
					return Err(Cause.to_string());
				},
			};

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
			Schema:"Land.Development.QueryReply/0",

			Status:"Candidate",

			Element:Request.Element.clone(),

			Demand:Name.to_owned(),

			Revision,

			Projection,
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
pub fn Load(Path:&Path) -> Result<Request> {
	let Bytes = match std::fs::read(Path) {
		Ok(It) => It,

		Err(Cause) => {
			return Err(format!("{}: {}", Path.display(), Cause));
		},
	};

	match Bytes.len() <= 64 * 1024 {
		true => {},

		false => {
			return Err(format!(
				"{} exceeds the Require budget",
				Path.display()
			));
		},
	}

	let Text = match std::str::from_utf8(&Bytes) {
		Ok(It) => It,

		Err(Cause) => {
			return Err(format!("{}: {}", Path.display(), Cause));
		},
	};

	match toml::from_str(Text) {
		Ok(It) => Ok(It),

		Err(Cause) => Err(format!("{}: {}", Path.display(), Cause)),
	}
}

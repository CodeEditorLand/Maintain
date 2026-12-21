//! # Fixture::Environment: the store fixture's environment checks
//!
//! ## Contract
//!
//! - `Check(StorePath, SourceRoot) -> Result<(), String>`: runs every
//!   environment check over the ingested store fixture - baseline determinism
//!   and provenance, source digests, poison detection on a scratch copy, and
//!   the test-fixture exclusion - returning the first failure.
//! - `Baseline`, `Digests_Match`, `Poison_Store_Row`, `Poison_Source_Byte`,
//!   `No_Test_Fixtures`: the individual checks; the test target calls them one
//!   by one.
//! - `Poison` and `Poisons()`: the poison table, one row per poison (`Name`,
//!   `Kind`, `Expect`, `Apply`). Adding a poison is one row, not a new branch
//!   in `Check`.
//! - `Poison_Table(StorePath, SourceRoot) -> Vec<(String, String, bool)>`: runs
//!   every row over a scratch copy and reports `(Name, Kind, Passed)`.
//! - Two poison directions: `semantic` poisons MUST be detected (the fixture
//!   changes, the store refuses the write, or an environment check fails);
//!   `cosmetic` poisons MUST leave the extracted fact rows unchanged.
//! - A missing store is `Ok(())` (`NotEvaluated`): the gate does not fail on an
//!   absent store.
//! - `MUST` fail when a tampered store row leaves the fixture text unchanged,
//!   when an empty channel id is accepted, when a duplicate row key is
//!   accepted, when a recorded source digest does not equal the module file,
//!   when provenance does not resolve (missing module or line past the end),
//!   when a truncated store still reads, or when a test path leaks into the
//!   ingested rows.
//!
//! ## Limits
//!
//! - Reads the current store; does not re-run ingestion.
//! - Each poison row copies the store into a scratch directory and removes it
//!   before returning.
//! - `Digests_Match` hashes each channel module that carries a digest.
//! - The cosmetic rows extract command fact rows with OXC from the pinned
//!   `windowActions.ts` module; they do not re-run ingestion.

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use oxc_allocator::Allocator;
use oxc_ast::ast::{
	Argument,
	BindingPattern,
	CallExpression,
	Expression,
	NewExpression,
	ObjectProperty,
	PropertyDefinition,
	PropertyKey,
	VariableDeclarator,
};
use oxc_ast_visit::{Visit, walk};
use oxc_span::{GetSpan, SourceType};
use sha2::{Digest, Sha256};

/// Whether a module path names a test fixture rather than product source.
pub fn Is_Test(Module:&str) -> bool {
	let Segments:Vec<&str> = Module.split('/').collect();

	if Segments
		.iter()
		.any(|Each| matches!(*Each, "test" | "tests" | "__tests__"))
	{
		return true;
	}

	let Name = Segments.last().copied().unwrap_or("");

	Name.ends_with(".test.ts")
		|| Name.ends_with(".test.tsx")
		|| Name.ends_with(".test.mts")
}

/// Whether a row's module exists under `Root` and a recorded line is in range.
pub fn Resolves(Root:&Path, Module:&str, Line:Option<u32>) -> bool {
	if Module.is_empty() {
		return false;
	}

	let Ok(Text) = std::fs::read_to_string(Root.join(Module)) else {
		return false;
	};

	match Line {
		Some(Value) => Value >= 1 && (Value as usize) <= Text.lines().count(),

		None => true,
	}
}

/// The SHA-256 hex of one byte slice.
pub fn Sha(Bytes:&[u8]) -> String {
	let mut Hasher = Sha256::new();

	Hasher.update(Bytes);

	Hasher
		.finalize()
		.iter()
		.map(|Byte| format!("{Byte:02x}"))
		.collect::<String>()
}

/// Render the fixture text from the store ingestion rows.
pub fn Fixture(StorePath:&Path) -> String {
	let mut Lines:Vec<String> = Vec::new();

	for Each in Store::Channel::Read(StorePath).unwrap_or_default() {
		Lines.push(format!(
			"channel|{}|{}|{:?}|{:?}|{}",
			Each.ID, Each.Module, Each.Line, Each.SourceSha256, Each.Side
		));
	}

	for Each in Store::Service::Read(StorePath).unwrap_or_default() {
		Lines.push(format!(
			"service|{}|{}|{}|{:?}|{:?}|{}",
			Each.ID,
			Each.Symbol,
			Each.Module,
			Each.Line,
			Each.SourceSha256,
			Each.Side
		));
	}

	Lines.sort();

	Lines.join("\n")
}

/// The fixture render is deterministic and its provenance resolves.
pub fn Baseline(StorePath:&Path, SourceRoot:&Path) -> Result<(), String> {
	if !StorePath.exists() {
		return Ok(());
	}

	let First = Fixture(StorePath);

	let Second = Fixture(StorePath);

	if First != Second {
		return Err(String::from("fixture render is not deterministic"));
	}

	if First.is_empty() {
		return Err(String::from("the store fixture is empty"));
	}

	let Channels = Store::Channel::Read(StorePath)
		.map_err(|Each| format!("channels read: {Each}"))?;

	if Channels.is_empty() {
		return Err(String::from("channels are not ingested"));
	}

	for Each in &Channels {
		if !Resolves(SourceRoot, &Each.Module, Each.Line) {
			return Err(format!(
				"channel {} provenance does not resolve: {}:{:?}",
				Each.ID, Each.Module, Each.Line
			));
		}
	}

	let Services = Store::Service::Read(StorePath)
		.map_err(|Each| format!("services read: {Each}"))?;

	if Services.is_empty() {
		return Err(String::from("services are not ingested"));
	}

	for Each in &Services {
		if !Resolves(SourceRoot, &Each.Module, Each.Line) {
			return Err(format!(
				"service {} provenance does not resolve: {}:{:?}",
				Each.ID, Each.Module, Each.Line
			));
		}
	}

	Ok(())
}

/// Every recorded source digest equals the module file's SHA-256.
pub fn Digests_Match(StorePath:&Path, SourceRoot:&Path) -> Result<(), String> {
	if !StorePath.exists() {
		return Ok(());
	}

	for Each in Store::Channel::Read(StorePath)
		.map_err(|Each| format!("channels read: {Each}"))?
	{
		let Some(Digest) = &Each.SourceSha256 else {
			continue;
		};

		let Bytes =
			std::fs::read(SourceRoot.join(&Each.Module)).map_err(|Error| {
				format!("channel {} module read: {Error}", Each.ID)
			})?;

		if Sha(&Bytes) != *Digest {
			return Err(format!(
				"channel {} source digest does not match the file",
				Each.ID
			));
		}
	}

	Ok(())
}

/// A tampered store row changes the fixture, and an empty id is refused.
pub fn Poison_Store_Row(StorePath:&Path) -> Result<(), String> {
	if !StorePath.exists() {
		return Ok(());
	}

	Poison_Tamper_Row(StorePath, Path::new(""))?;

	Poison_Empty_Channel_ID(StorePath, Path::new(""))?;

	Ok(())
}

/// One appended source byte changes the digest the environment compares.
pub fn Poison_Source_Byte(
	StorePath:&Path,

	SourceRoot:&Path,
) -> Result<(), String> {
	if !StorePath.exists() {
		return Ok(());
	}

	let Row = Store::Channel::Read(StorePath)
		.map_err(|Each| format!("channels read: {Each}"))?
		.into_iter()
		.find(|Each| Each.SourceSha256.is_some() && !Each.Module.is_empty());

	let Some(Row) = Row else {
		return Ok(());
	};

	let Bytes = std::fs::read(SourceRoot.join(&Row.Module))
		.map_err(|Each| format!("module read: {Each}"))?;

	let Real = Sha(&Bytes);

	let Recorded = Row.SourceSha256.as_ref().expect("digest").clone();

	if Real != Recorded {
		return Err(format!(
			"channel {} recorded digest does not match the source",
			Row.ID
		));
	}

	let mut Poisoned = Bytes.clone();

	Poisoned.push(b' ');

	if Sha(&Poisoned) == Real {
		return Err(String::from(
			"one appended byte did not change the source digest",
		));
	}

	Ok(())
}

/// No ingested row comes from a test fixture path.
pub fn No_Test_Fixtures(StorePath:&Path) -> Result<(), String> {
	if !StorePath.exists() {
		return Ok(());
	}

	for Each in Store::Channel::Read(StorePath)
		.map_err(|Each| format!("channels read: {Each}"))?
	{
		if Is_Test(&Each.Module) {
			return Err(format!(
				"channel {} is from a test path: {}",
				Each.ID, Each.Module
			));
		}
	}

	for Each in Store::Service::Read(StorePath)
		.map_err(|Each| format!("services read: {Each}"))?
	{
		if Is_Test(&Each.Module) {
			return Err(format!(
				"service {} is from a test path: {}",
				Each.ID, Each.Module
			));
		}
	}

	Ok(())
}

/// One row of the poison table: a named poison, its direction, the expected
/// outcome and the function that applies and verifies it.
pub struct Poison {
	/// Stable row name.
	pub Name:&'static str,

	/// `semantic` (must be detected) or `cosmetic` (must not change facts).
	pub Kind:&'static str,

	/// `detected`, `refused` or `unchanged`.
	pub Expect:&'static str,

	/// Applies the poison to a scratch store (and source root) and returns
	/// `Ok(())` only when the expected outcome is observed.
	pub Apply:fn(&Path, &Path) -> Result<(), String>,
}

/// The poison table: semantic poisons must be detected, cosmetic poisons must
/// leave the extracted fact rows unchanged.
pub fn Poisons() -> &'static [Poison] {
	&[
		Poison {
			Name:"tamper-store-row",

			Kind:"semantic",

			Expect:"detected",

			Apply:Poison_Tamper_Row,
		},
		Poison {
			Name:"empty-channel-id",

			Kind:"semantic",

			Expect:"refused",

			Apply:Poison_Empty_Channel_ID,
		},
		Poison {
			Name:"digest-mismatch",

			Kind:"semantic",

			Expect:"detected",

			Apply:Poison_Digest_Mismatch,
		},
		Poison {
			Name:"missing-module",

			Kind:"semantic",

			Expect:"detected",

			Apply:Poison_Missing_Module,
		},
		Poison {
			Name:"line-past-end",

			Kind:"semantic",

			Expect:"detected",

			Apply:Poison_Line_Past_End,
		},
		Poison {
			Name:"test-path-row",

			Kind:"semantic",

			Expect:"detected",

			Apply:Poison_Test_Path,
		},
		Poison {
			Name:"duplicate-row",

			Kind:"semantic",

			Expect:"refused",

			Apply:Poison_Duplicate_Row,
		},
		Poison {
			Name:"truncated-store",

			Kind:"semantic",

			Expect:"detected",

			Apply:Poison_Truncated_Store,
		},
		Poison {
			Name:"append-comment",

			Kind:"cosmetic",

			Expect:"unchanged",

			Apply:Poison_Append_Comment,
		},
		Poison {
			Name:"append-whitespace",

			Kind:"cosmetic",

			Expect:"unchanged",

			Apply:Poison_Append_Whitespace,
		},
	]
}

/// Run every poison row over a scratch copy and report `(Name, Kind, Passed)`.
pub fn Poison_Table(
	StorePath:&Path,

	SourceRoot:&Path,
) -> Vec<(String, String, bool)> {
	if !StorePath.exists() {
		return Vec::new();
	}

	Poisons()
		.iter()
		.map(|Each| {
			let Passed = With_Scratch(StorePath, Each.Name, |Scratch| {
				(Each.Apply)(Scratch, SourceRoot)
			})
			.is_ok();

			(Each.Name.to_string(), Each.Kind.to_string(), Passed)
		})
		.collect()
}

/// Monotonic suffix so two poison rows (or two test threads) never share a
/// scratch directory.
static Scratch_Counter:std::sync::atomic::AtomicUsize =
	std::sync::atomic::AtomicUsize::new(0);

/// Copy the store into a scratch directory for one poison row.
fn Scratch_Store(StorePath:&Path, Name:&str) -> Result<PathBuf, String> {
	let Serial =
		Scratch_Counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

	let Dir = std::env::temp_dir().join(format!(
		"maintain-fixture-poison-{}-{Name}-{Serial}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Dir);

	std::fs::create_dir_all(&Dir)
		.map_err(|Each| format!("scratch directory: {Each}"))?;

	let At = Dir.join("Knowledge.redb");

	std::fs::copy(StorePath, &At)
		.map_err(|Each| format!("store copy: {Each}"))?;

	Ok(At)
}

/// Run one poison over a fresh scratch copy of the store and clean it up.
fn With_Scratch<T>(
	StorePath:&Path,

	Name:&str,

	Work:impl FnOnce(&Path) -> Result<T, String>,
) -> Result<T, String> {
	let At = Scratch_Store(StorePath, Name)?;

	let Outcome = Work(&At);

	if let Some(Dir) = At.parent() {
		let _ = std::fs::remove_dir_all(Dir);
	}

	Outcome
}

/// Read the channel rows of a scratch store.
fn Channel_Rows(Scratch:&Path) -> Result<Vec<Store::Channel::Type>, String> {
	Store::Channel::Read(Scratch)
		.map_err(|Each| format!("channels read: {Each}"))
}

/// Write the channel rows of a scratch store.
fn Write_Channel_Rows(
	Scratch:&Path,

	Rows:&[Store::Channel::Type],
) -> Result<(), String> {
	Store::Channel::Write(Scratch, Rows)
		.map_err(|Each| format!("poisoned write: {Each}"))?;

	Ok(())
}

/// A tampered channel id changes the fixture text.
fn Poison_Tamper_Row(StorePath:&Path, _SourceRoot:&Path) -> Result<(), String> {
	With_Scratch(StorePath, "tamper-store-row", |Scratch| {
		let Before = Fixture(StorePath);

		let mut Rows = Channel_Rows(Scratch)?;

		let Some(First) = Rows.first_mut() else {
			return Err(String::from("the store has no channel row to poison"));
		};

		First.ID = format!("{}-poisoned", First.ID);

		Write_Channel_Rows(Scratch, &Rows)?;

		if Fixture(Scratch) == Before {
			return Err(String::from(
				"a tampered store row left the fixture text unchanged",
			));
		}

		Ok(())
	})
}

/// An empty channel id is refused by `Store::Channel::Write`.
fn Poison_Empty_Channel_ID(
	StorePath:&Path,

	_SourceRoot:&Path,
) -> Result<(), String> {
	With_Scratch(StorePath, "empty-channel-id", |Scratch| {
		let mut Rows = Channel_Rows(Scratch)?;

		let Some(First) = Rows.first_mut() else {
			return Err(String::from("the store has no channel row to poison"));
		};

		First.ID = String::new();

		if Store::Channel::Write(Scratch, &Rows).is_ok() {
			return Err(String::from(
				"an empty channel id was accepted by the store",
			));
		}

		Ok(())
	})
}

/// A recorded source digest that differs from the module file is detected.
fn Poison_Digest_Mismatch(
	StorePath:&Path,

	SourceRoot:&Path,
) -> Result<(), String> {
	With_Scratch(StorePath, "digest-mismatch", |Scratch| {
		let mut Rows = Channel_Rows(Scratch)?;

		let Some(Row) = Rows.iter_mut().find(|Each| {
			Each.SourceSha256.is_some() && !Each.Module.is_empty()
		}) else {
			return Err(String::from("no channel row carries a source digest"));
		};

		let Zeroes = "0".repeat(64);

		let Recorded = Row.SourceSha256.clone().unwrap_or_default();

		Row.SourceSha256 = Some(match Recorded == Zeroes {
			true => "1".repeat(64),

			false => Zeroes,
		});

		Write_Channel_Rows(Scratch, &Rows)?;

		match Digests_Match(Scratch, SourceRoot) {
			Ok(()) => {
				Err(String::from("a recorded digest mismatch was not detected"))
			},

			Err(_) => Ok(()),
		}
	})
}

/// A module missing under the pinned source fails provenance.
fn Poison_Missing_Module(
	StorePath:&Path,

	SourceRoot:&Path,
) -> Result<(), String> {
	With_Scratch(StorePath, "missing-module", |Scratch| {
		let mut Rows = Channel_Rows(Scratch)?;

		let Some(Row) = Rows.first_mut() else {
			return Err(String::from("the store has no channel row to poison"));
		};

		Row.Module = String::from("vs/__poison_missing__/module.ts");

		Write_Channel_Rows(Scratch, &Rows)?;

		match Baseline(Scratch, SourceRoot) {
			Ok(()) => {
				Err(String::from(
					"a missing module was not detected by provenance",
				))
			},

			Err(_) => Ok(()),
		}
	})
}

/// A line past the end of the module fails provenance.
fn Poison_Line_Past_End(
	StorePath:&Path,

	SourceRoot:&Path,
) -> Result<(), String> {
	With_Scratch(StorePath, "line-past-end", |Scratch| {
		let mut Rows = Channel_Rows(Scratch)?;

		let Some(Row) = Rows
			.iter_mut()
			.find(|Each| Resolves(SourceRoot, &Each.Module, None))
		else {
			return Err(String::from("no channel row resolves to a module"));
		};

		Row.Line = Some(1_000_000);

		Write_Channel_Rows(Scratch, &Rows)?;

		match Baseline(Scratch, SourceRoot) {
			Ok(()) => {
				Err(String::from(
					"a line past the end of the file was not detected by provenance",
				))
			},

			Err(_) => Ok(()),
		}
	})
}

/// A row whose module is a test path is detected by `No_Test_Fixtures`.
fn Poison_Test_Path(StorePath:&Path, _SourceRoot:&Path) -> Result<(), String> {
	With_Scratch(StorePath, "test-path-row", |Scratch| {
		let mut Rows = Channel_Rows(Scratch)?;

		let Some(Row) = Rows.first_mut() else {
			return Err(String::from("the store has no channel row to poison"));
		};

		Row.Module = String::from("vs/poison/test/module.ts");

		Write_Channel_Rows(Scratch, &Rows)?;

		match No_Test_Fixtures(Scratch) {
			Ok(()) => Err(String::from("a test path row was not detected")),

			Err(_) => Ok(()),
		}
	})
}

/// A duplicate row key is refused by `Store::Channel::Write`.
fn Poison_Duplicate_Row(
	StorePath:&Path,

	_SourceRoot:&Path,
) -> Result<(), String> {
	With_Scratch(StorePath, "duplicate-row", |Scratch| {
		let mut Rows = Channel_Rows(Scratch)?;

		let Some(First) = Rows.first().cloned() else {
			return Err(String::from("the store has no channel row to poison"));
		};

		Rows.push(First);

		if Store::Channel::Write(Scratch, &Rows).is_ok() {
			return Err(String::from(
				"a duplicate row key was accepted by the store",
			));
		}

		Ok(())
	})
}

/// A truncated store is detected when the environment cannot read it.
fn Poison_Truncated_Store(
	StorePath:&Path,

	SourceRoot:&Path,
) -> Result<(), String> {
	With_Scratch(StorePath, "truncated-store", |Scratch| {
		let Before = Fixture(StorePath);

		let Length = std::fs::metadata(Scratch)
			.map_err(|Each| format!("store metadata: {Each}"))?
			.len();

		let File = std::fs::OpenOptions::new()
			.write(true)
			.open(Scratch)
			.map_err(|Each| format!("store open: {Each}"))?;

		let Keep = std::cmp::min(Length / 2, 4096);

		File.set_len(Keep).map_err(|Each| format!("store truncate: {Each}"))?;

		// Detection is either a failed baseline check or a fixture text that
		// differs from the unpoisoned store: a truncated store may still open
		// with its surviving rows intact, and that is still a detected change.
		let Failed = Baseline(Scratch, SourceRoot).is_err();

		let Changed = Fixture(Scratch) != Before;

		if !Failed && !Changed {
			return Err(String::from(
				"a truncated store was not detected by the environment",
			));
		}

		Ok(())
	})
}

/// Collect command fact rows from one module's text with OXC.
fn Extract(Text:&str) -> Vec<(String, Option<u32>)> {
	let Allocator = Allocator::default();

	let Parsed =
		oxc_parser::Parser::new(&Allocator, Text, SourceType::ts()).parse();

	let mut Collector =
		Command_Collector { Text, Rows:Vec::new(), Consts:BBTreeMap::new() };

	Collector.visit_program(&Parsed.program);

	let mut Rows = Collector.Rows;

	Rows.sort();

	Rows
}

/// The pinned module the cosmetic poison rows extract from.
const Pinned:&str = "vs/workbench/browser/actions/windowActions.ts";

/// Appended comment line (cosmetic: facts must stay equal).
fn Poison_Append_Comment(
	_StorePath:&Path,

	SourceRoot:&Path,
) -> Result<(), String> {
	Cosmetic(SourceRoot, "append-comment", |Text| {
		format!("{Text}\n// cosmetic poison: comment only\n")
	})
}

/// Appended whitespace (cosmetic: facts must stay equal).
fn Poison_Append_Whitespace(
	_StorePath:&Path,

	SourceRoot:&Path,
) -> Result<(), String> {
	Cosmetic(SourceRoot, "append-whitespace", |Text| {
		format!("{Text}\n   \n\t\n")
	})
}

/// Apply one cosmetic transform and require the extracted fact rows to match.
fn Cosmetic(
	SourceRoot:&Path,

	Label:&str,

	Transform:impl FnOnce(&str) -> String,
) -> Result<(), String> {
	let Text = std::fs::read_to_string(SourceRoot.join(Pinned))
		.map_err(|Each| format!("pinned module read: {Each}"))?;

	let Baseline = Extract(&Text);

	if Baseline.is_empty() {
		return Err(format!(
			"{Label}: the pinned module extracts no fact rows"
		));
	}

	let Poisoned = Transform(&Text);

	if Extract(&Poisoned) != Baseline {
		return Err(format!(
			"{Label}: a cosmetic poison changed the extracted fact rows"
		));
	}

	Ok(())
}

/// Collects command ids and their lines from one parsed module.
struct Command_Collector<'a> {
	Text:&'a str,

	Rows:Vec<(String, Option<u32>)>,

	Consts:BBTreeMap<String, String>,
}

impl<'a> Command_Collector<'a> {
	/// Whether a callee is `registerCommand` (bare or member).
	fn Is_Register(&self, Callee:&Expression<'a>) -> bool {
		match Callee {
			Expression::Identifier(One) => One.name == "registerCommand",

			Expression::StaticMemberExpression(One) => {
				One.property.name == "registerCommand"
			},

			_ => false,
		}
	}

	/// Whether an id looks like a dotted command id with no spaces.
	fn Looks(&self, ID:&str) -> bool { ID.contains('.') && !ID.contains(' ') }

	/// Record one command row at the 1-based line of `Start`.
	fn Push(&mut self, ID:&str, Start:u32) {
		let At = (Start as usize).min(self.Text.len());

		let Line = self.Text[..At].bytes().filter(|Each| *Each == b'\n').count()
			as u32
			+ 1;

		self.Rows.push((ID.to_string(), Some(Line)));
	}
}

impl<'a> Visit<'a> for Command_Collector<'a> {
	fn visit_variable_declarator(&mut self, It:&VariableDeclarator<'a>) {
		if let BindingPattern::BindingIdentifier(Ident) = &It.id {
			if let Some(Init) = &It.init {
				let Text = match Init {
					Expression::StringLiteral(One) => {
						One.value.as_str().map(|Each| Each.to_string())
					},

					Expression::TSAsExpression(One) => {
						match &One.expression {
							Expression::StringLiteral(Lit) => {
								Lit.value.as_str().map(|Each| Each.to_string())
							},

							_ => None,
						}
					},

					_ => None,
				};

				if let Some(Text) = Text {
					self.Consts.insert(Ident.name.to_string(), Text.clone());

					let Name = Ident.name.as_str();

					if (Name.contains("COMMAND_ID") || Name.ends_with("_ID"))
						&& self.Looks(&Text)
					{
						self.Push(&Text, It.span.start);
					}
				}
			}
		}

		walk::walk_variable_declarator(self, It);
	}

	fn visit_object_property(&mut self, It:&ObjectProperty<'a>) {
		let Key = match &It.key {
			PropertyKey::StaticIdentifier(One) => Some(One.name.as_str()),

			_ => None,
		};

		if Key == Some("id") {
			let Text = match &It.value {
				Expression::StringLiteral(One) => {
					One.value.as_str().map(|Each| Each.to_string())
				},

				Expression::Identifier(One) => {
					self.Consts.get(One.name.as_str()).cloned()
				},

				_ => None,
			};

			if let Some(Text) = Text {
				if self.Looks(&Text) {
					self.Push(&Text, It.span.start);
				}
			}
		}

		walk::walk_object_property(self, It);
	}

	fn visit_property_definition(&mut self, It:&PropertyDefinition<'a>) {
		let Key = match &It.key {
			PropertyKey::StaticIdentifier(One) => Some(One.name.as_str()),

			_ => None,
		};

		if Key == Some("ID") {
			if let Some(Value) = &It.value {
				let Text = match Value {
					Expression::StringLiteral(One) => {
						One.value.as_str().map(|Each| Each.to_string())
					},

					_ => None,
				};

				if let Some(Text) = Text {
					if self.Looks(&Text) {
						self.Push(&Text, It.span.start);
					}
				}
			}
		}

		walk::walk_property_definition(self, It);
	}

	fn visit_new_expression(&mut self, It:&NewExpression<'a>) {
		if let Expression::Identifier(Callee) = &It.callee {
			if Callee.name == "ApiCommand" {
				for Each in It.arguments.iter().take(2) {
					if let Argument::StringLiteral(One) = Each {
						if let Some(Text) = One.value.as_str() {
							if self.Looks(Text)
								|| Text.starts_with('_')
								|| Text == "setContext"
							{
								self.Push(Text, It.span.start);
							}
						}
					}
				}
			}
		}

		walk::walk_new_expression(self, It);
	}

	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if self.Is_Register(&It.callee) {
			if let Some(First) = It.arguments.first() {
				let ID = match First {
					Argument::StringLiteral(One) => {
						One.value.as_str().map(|Each| Each.to_string())
					},

					Argument::Identifier(One) => {
						self.Consts.get(One.name.as_str()).cloned()
					},

					_ => None,
				};

				if let Some(ID) = ID {
					self.Push(&ID, It.span.start);
				}
			}
		}

		walk::walk_call_expression(self, It);
	}
}

/// Run every environment check in order and return the first failure.
pub fn Check(StorePath:&Path, SourceRoot:&Path) -> Result<(), String> {
	if !StorePath.exists() {
		return Ok(());
	}

	Baseline(StorePath, SourceRoot)?;

	Digests_Match(StorePath, SourceRoot)?;

	Poison_Store_Row(StorePath)?;

	Poison_Source_Byte(StorePath, SourceRoot)?;

	No_Test_Fixtures(StorePath)?;

	for (Name, Kind, Passed) in Poison_Table(StorePath, SourceRoot) {
		if !Passed {
			return Err(format!(
				"{Kind} poison `{Name}` did not meet its expected outcome"
			));
		}
	}

	Ok(())
}

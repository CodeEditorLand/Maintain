//! # CodegenSync::Sync::Vocabulary::Discard::Render: render the discard vocabulary as a typed Rust table
//!
//! ## Contract
//!
//! - `Fn(Found:&[Record::ProjectRecordRow]) -> Type<String>`: render the
//!   discard vocabulary as a typed Rust table with `SOURCE`, `COUNT`, `Row` and
//!   `REASONS`, sorted by (Reason, File), built as `quote!` tokens with one
//!   shared `STRINGS` pool and two `u16` columns (`Hosted::Code::Pool`),
//!   formatted through `Hosted::Code::Try_Pretty`; no per-row struct literal
//!   repeats a string.
//! - `MUST NOT` write; the caller owns the dry-run and write decision.

/// Render the discard vocabulary as a typed Rust table.
pub fn Fn(Found: &[Record::ProjectRecordRow]) -> ErrorResultType<String> {
	let Source_Literal =
		Hosted::Code::Literal::Fn(super::Constants::Producer::Const);

	let Count = Found.len();

	let mut Pool = Hosted::Code::Pool::Pool::Empty();

	let mut Reasons: Vec<u16> = Vec::new();

	let mut Files: Vec<u16> = Vec::new();

	for Each in Found {
		Reasons.push(Pool.Intern(&Each.Reason));

		Files.push(Pool.Intern(&Each.File));
	}

	let Strings = Pool.Render_Strings("STRINGS");

	let Text_Fn = Hosted::Code::Pool::Pool::Render_Text_Fn("Text");

	let Reason_Column =
		Hosted::Code::Pool::Pool::Render_Column_u16("REASON", &Reasons);

	let File_Column =
		Hosted::Code::Pool::Pool::Render_Column_u16("FILE", &Files);

	let Tokens = quote! {
		/// The generator that wrote this table.
		pub const SOURCE:&str = #Source_Literal;

		/// Number of acknowledgement rows.
		pub const COUNT:usize = #Count;

		/// One intentional null acknowledgement row.
		#[allow(non_snake_case)]
		#[derive(Clone, Copy, Debug)]
		pub struct Row {
			/// The reason literal text passed to `Reason::New`.
			pub Reason:&'static str,

			/// The source file path relative to the Land root.
			pub File:&'static str,
		}

		/// Shared discard string pool.
		#Strings

		#Reason_Column

		#File_Column

		/// Maps each Row field to its packed column, in struct field order.
		const COLUMNS:&[(&str, &[u16])] = &[
			("Reason", REASON),

			("File", FILE),
		];

		#Text_Fn

		const fn Build_Reasons() -> [Row; #Count] {
			let mut Rows:[Row; #Count] = [Row { Reason:"", File:"" }; #Count];

			let mut Index = 0usize;

			while Index < #Count {
				Rows[Index] = Row {
					Reason: Text(STRINGS, REASON, Index),

					File: Text(STRINGS, FILE, Index),
				};

				Index += 1;
			}

			Rows
		}

		/// Every acknowledgement row, sorted by (Reason, File).
		pub const REASONS:&[Row] = &Build_Reasons();
	};

	let Header = "//! # Mountain::Generated::IPC::DiscardVocabulary: typed discard reason rows\n\
//!\n\
//! ## Contract\n\
//!\n\
//! - `SOURCE` and `COUNT`: the generator source path and number of acknowledgement rows.\n\
//! - `Row` and `REASONS`: one typed discard reason row per intentional null acknowledgement in the Mountain IPC handler tree, sorted by `(Reason, File)`, built from one shared `STRINGS` pool with packed columns.\n\
//! - `Containers`: canonical `Notice<DiscardVocabularySubject>` projection of every row.\n\
//!\n\
//! ## Limits\n\
//!\n\
//! - Data only; `Maintain Codegen Sync` regenerates it from the Mountain IPC handler tree.\n\
// One typed discard reason row per intentional null acknowledgement in the Mountain IPC handler tree.\n\
// Do not edit by hand; run `Maintain Codegen Sync`.\n\n";

	let mut Text = String::from(Header);

	Text.push_str(
		&Hosted::Code::Try_Pretty::Fn(Tokens)
			.map_err(RuntimeErrorEnum::Manifest)?,
	);

	Text.push_str(&Containers()?);

	Ok(Text)
}

/// Render the canonical Container projection of the discard vocabulary rows.
fn Containers() -> ErrorResultType<String> {
	Hosted::Code::Try_Pretty::Fn(quote! {

/// Canonical Container projection of every discard vocabulary row.
pub mod Containers {
	use Common::Notice::{
		AbilityFields, Channel, ContainerMeasure, ContextFields, LayoutFields, Link,
		LinkFields, NoFacets, Notice, NoticeStatus, OriginFields, References, RuleFields,
		ShapeFields, StoreFields, ViewFields, WireFields,
	};

	/// Typed Body of one discard vocabulary Container row.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct Body {
		pub Reason:String,
		pub File:String,
	}

	/// Container subject Kind of one discard vocabulary row.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
	pub struct DiscardVocabularySubject;

	impl Common::Notice::Kind for DiscardVocabularySubject {
		type Body = Body;

		type Status = NoticeStatus::Enum;

		type Authority = String;

		type Rule = RuleFields;

		type Origin = OriginFields;

		type Measure = ContainerMeasure;

		type Context = ContextFields;

		type Link = LinkFields;

		type Ability = AbilityFields;

		type View = ViewFields;

		type Store = StoreFields;

		type Layout = LayoutFields;

		type Wire = WireFields;

		type Shape = ShapeFields;

		type Channel = Channel;

		type Facets = NoFacets;

		const Name:&'static str = "DiscardVocabulary";
	}

	/// One discard vocabulary Container row: `Notice<DiscardVocabularySubject>`.
	pub type DiscardNotice = Notice<DiscardVocabularySubject>;

	/// Every discard vocabulary row as a canonical Container row.
	pub fn Rows() -> Vec<DiscardNotice> {
		super::REASONS
			.iter()
			.map(|Each| {
				DiscardNotice::From_Parts(
					format!("Discard:{}:{}", Each.Reason, Each.File),

					Body { Reason:Each.Reason.to_string(), File:Each.File.to_string() },

					NoticeStatus::Enum::Declared,

					String::from("DiscardVocabulary"),

					RuleFields::default(),

					OriginFields {
						Generator:String::from("Maintain.Codegen.Sync"),
						Upstream_Version:String::from("discard-vocabulary/1"),
						Upstream_Digest:String::new(),
						Certificate:String::new(),
						Source:String::from("Element/Mountain/Configuration/Source/IPC/Generated/DiscardVocabulary.rs"),
					},

					ContainerMeasure::default(),

					ContextFields::default(),

					LinkFields::default(),

					AbilityFields::default(),

					ViewFields::default(),

					StoreFields::default(),

					LayoutFields::default(),

					WireFields::default(),

					ShapeFields::default(),

					Channel::default(),

					NoFacets,
				)
			})
			.collect()
	}

	/// Every `References` Link from a discard row to its source file identity.
	pub fn References_Links() -> Vec<Link<References>> {
		Rows()
			.iter()
			.map(|Row| Link::<References>::New(Row.NoticeID.clone(), format!("File:{}", Row.Body.File), String::from("file")))
			.collect()
	}
}

	}).map_err(RuntimeErrorEnum::Manifest)
}

#[cfg(test)]
mod Tests {
	use super::*;

	fn Row(Reason: &str, File: &str) -> Record::ProjectRecordRow {
		Record::ProjectRecordRow {
			Reason: Reason.to_string(),

			File: File.to_string(),
		}
	}

	#[test]
	fn Renders_Compact_Pooled_Discard_Rows() {
		let Found = vec![
			Row("Alpha:One", "Element/Mountain/Alpha.rs"),
			Row("Alpha:One", "Element/Mountain/Beta.rs"),
			Row("Gamma:Two", "Element/Mountain/Alpha.rs"),
		];

		let Text = Fn(&Found).expect("discard render");

		assert!(syn::parse_file(&Text).is_ok(), "{Text}");

		assert!(
			Text.contains("pub const COUNT: usize = 3usize;")
				|| Text.contains("pub const COUNT: usize = 3;")
		);

		assert!(Text.contains("const fn Build_Reasons() -> [Row; 3] {"));

		assert!(Text.contains("pub const REASONS: &[Row] = &Build_Reasons();"));

		assert!(!Text.contains("Row { Reason: \""));

		for Value in [
			"Alpha:One",
			"Element/Mountain/Alpha.rs",
			"Element/Mountain/Beta.rs",
			"Gamma:Two",
		] {
			assert_eq!(
				Text.matches(&format!("\"{Value}\"")).count(),
				1,
				"{Value} interned once: {Text}"
			);
		}
	}
}

use quote::quote;
use ::DeriveDiscard::Discard::Project::Record;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

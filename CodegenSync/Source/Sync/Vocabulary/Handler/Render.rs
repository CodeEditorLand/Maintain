//! # CodegenSync::Sync::Vocabulary::Handler::Render: render the handler registry as a typed Rust table
//!
//! ## Contract
//!
//! - `Fn(Found:&[Record::ProjectHandlerRow], Owners:&WireOwner::Rows) ->
//!   Type<String>`: render the handler registry as a typed Rust table with
//!   `SOURCE`, `COUNT`, `Handler` and `HANDLERS`, sorted by wire name, built as
//!   `quote!` tokens with one shared `STRINGS` pool and four `u16` packed
//!   columns decoded by `const fn Build_Handlers` (`Hosted::Code::Pool`),
//!   formatted through `Hosted::Code::Try_Pretty`.
//! - The canonical Container projection module is composed as `quote!` tokens
//!   through `Try_Pretty`; the WireOwner tables follow the handler table.
//! - `MUST NOT` write; the caller owns the dry-run and write decision.

/// Render the handler registry as a typed Rust table, followed by the derived
/// per-wire owner classification and stock main-process channel mapping tables.
pub fn Fn(
	Found: &[Record::ProjectHandlerRow],

	Owners: &super::super::WireOwner::Rows,
) -> ErrorResultType<String> {
	let Source_Literal =
		Hosted::Code::Literal::Fn(super::Constants::Producer::Const);

	let Column_Count = Found.len();

	let mut Pool = Hosted::Code::Pool::Pool::Empty();

	let mut FunctionNames: Vec<u16> = Vec::new();

	let mut WireNames: Vec<u16> = Vec::new();

	let mut Files: Vec<u16> = Vec::new();

	let mut Modules: Vec<u16> = Vec::new();

	for Each in Found {
		FunctionNames.push(Pool.Intern(&Each.FunctionName));

		WireNames.push(Pool.Intern(&Each.WireName));

		Files.push(Pool.Intern(&Each.File));

		Modules.push(Pool.Intern(&Each.Module));
	}

	let Strings = Pool.Render_Strings("STRINGS");

	let Text_Fn = Hosted::Code::Pool::Pool::Render_Text_Fn("Text");

	let Columns = [
		Hosted::Code::Pool::Pool::Render_Column_u16(
			"FUNCTION_NAME",
			&FunctionNames,
		),
		Hosted::Code::Pool::Pool::Render_Column_u16("WIRE_NAME", &WireNames),
		Hosted::Code::Pool::Pool::Render_Column_u16("FILE", &Files),
		Hosted::Code::Pool::Pool::Render_Column_u16("MODULE", &Modules),
	];

	let Tokens = quote! {
		/// Shared handler string pool.
		#Strings

		/// Maps each Handler field to its packed column, in struct field order.
		const COLUMNS:&[(&str, &[u16])] = &[
			("FunctionName", FUNCTION_NAME),

			("WireName", WIRE_NAME),

			("File", FILE),

			("Module", MODULE),
		];

		#(#Columns)*

		#Text_Fn

		const fn Build_Handlers() -> [Handler; #Column_Count] {
			let mut Rows:[Handler; #Column_Count] = [Handler { FunctionName:"", WireName:"", File:"", Module:"" }; #Column_Count];

			let mut Index = 0usize;

			while Index < #Column_Count {
				Rows[Index] = Handler {
					FunctionName: Text(STRINGS, FUNCTION_NAME, Index),

					WireName: Text(STRINGS, WIRE_NAME, Index),

					File: Text(STRINGS, FILE, Index),

					Module: Text(STRINGS, MODULE, Index),
				};

				Index += 1;
			}

			Rows
		}

		/// Every handler row, sorted by WireName.
		pub const HANDLERS:&[Handler] = &Build_Handlers();
	};

	let Header = quote! {
		/// The generator that wrote this table.
		pub const SOURCE:&str = #Source_Literal;

		/// Number of handler rows.
		pub const COUNT:usize = #Column_Count;

		/// One handler registry row.
		#[allow(non_snake_case)]
		#[derive(Clone, Copy, Debug)]
		pub struct Handler {
			/// The handler function name (`Route` or `Fn`).
			pub FunctionName:&'static str,

			/// The wire the handler is registered under.
			pub WireName:&'static str,

			/// The handler source file.
			pub File:&'static str,

			/// The handler module path.
			pub Module:&'static str,
		}
	};

	let mut Text = String::from(
		"//! # Mountain::Generated::IPC::HandlerRegistry: typed Mountain IPC handler registry\n\
//!\n\
//! ## Contract\n\
//!\n\
//! - `SOURCE` and `COUNT`: the generator source path and number of handler rows.\n\
//! - `Handler` and `HANDLERS`: one typed handler registry row per Mountain IPC handler export, sorted by `WireName`, with `FunctionName`, `WireName`, `File` and `Module`, built from one shared `STRINGS` pool with packed columns.\n\
//! - `WIRE_OWNERS`, `STOCK_CHANNELS`, `NATIVE_HOST_METHODS` and `STATE_CHANGING_NOTIFICATIONS`: the generated owner and channel tables appended by the same renderer.\n\
//! - `Containers`: canonical `Notice<HandlerRegistrySubject>` projection of every row.\n\
//!\n\
//! ## Limits\n\
//!\n\
//! - Data only; `Maintain Codegen Sync` regenerates it from the Mountain IPC handler tree.\n\
// One typed handler registry row per Mountain IPC handler export.\n\
// Do not edit by hand; run `Maintain Codegen Sync`.\n\n",
	);

	Text.push_str(
		&Hosted::Code::Try_Pretty::Fn(quote! { #Header #Tokens })
			.map_err(RuntimeErrorEnum::Manifest)?,
	);

	Text.push_str(&super::super::WireOwner::Render::Fn(Owners));

	Text.push_str(&Containers()?);

	Ok(Text)
}

/// Render the canonical Container projection of the handler registry rows.
fn Containers() -> ErrorResultType<String> {
	Hosted::Code::Try_Pretty::Fn(quote! {

/// Canonical Container projection of every handler registry row.
pub mod Containers {
	use Common::Notice::{
		AbilityFields, Channel, ContainerMeasure, ContextFields, LayoutFields, Link,
		LinkFields, NoFacets, Notice, NoticeStatus, OriginFields, Routes, RuleFields,
		ShapeFields, StoreFields, ViewFields, WireFields,
	};

	/// Typed Body of one handler registry Container row.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct Body {
		pub FunctionName:String,
		pub WireName:String,
		pub File:String,
		pub Module:String,
	}

	/// Container subject Kind of one handler registry row.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
	pub struct HandlerRegistrySubject;

	impl Common::Notice::Kind for HandlerRegistrySubject {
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

		const Name:&'static str = "HandlerRegistry";
	}

	/// One handler registry Container row: `Notice<HandlerRegistrySubject>`.
	pub type HandlerNotice = Notice<HandlerRegistrySubject>;

	/// Every handler registry row as a canonical Container row.
	pub fn Rows() -> Vec<HandlerNotice> {
		super::HANDLERS
			.iter()
			.map(|Each| {
				HandlerNotice::From_Parts(
					format!("Handler:{}", Each.WireName),

					Body {
						FunctionName:Each.FunctionName.to_string(),
						WireName:Each.WireName.to_string(),
						File:Each.File.to_string(),
						Module:Each.Module.to_string(),
					},

					NoticeStatus::Enum::Declared,

					String::from("HandlerRegistry"),

					RuleFields::default(),

					OriginFields {
						Generator:String::from("Maintain.Codegen.Sync"),
						Upstream_Version:String::from("handler-registry/1"),
						Upstream_Digest:String::new(),
						Certificate:String::new(),
						Source:String::from("Element/Mountain/Configuration/Source/IPC/Generated/HandlerRegistry.rs"),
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

	/// Every `Routes` Link from a handler row to its channel wire identity.
	pub fn Routes_Links() -> Vec<Link<Routes>> {
		Rows()
			.iter()
			.map(|Row| Link::<Routes>::New(Row.NoticeID.clone(), format!("Channel:{}", Row.Body.WireName), String::from("wire")))
			.collect()
	}
}

	}).map_err(RuntimeErrorEnum::Manifest)
}

use quote::quote;
use ::DeriveHandler::Handler::Project::Handler as Record;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

//! # CodegenProtocol::Protocol::Render: render Mountain/Vine RPC tables and the Vine proto from one row set
//!
//! ## Contract
//!
//! - `Mountain_RPC(<Rows>) -> String`: render Mountain's generated `RPC.rs`
//!   under the fenced `Rpc.md` header with the shape `Handler` table (`DIGEST`,
//!   `COUNT`, `HANDLERS`, `Find`, `Known`), the exact
//!   `ExtHostRPC/<Shape>/$<method>` `Method` table (`METHOD_DIGEST`,
//!   `METHOD_COUNT`, `METHODS`, `Find_Method`, `Method_Known`), the
//!   `MainThread*Shape` `Dispatch` table (`DISPATCH_DIGEST`, `DISPATCH_COUNT`,
//!   `DISPATCH`, `Find_Dispatch`, `Dispatch_Method`) and the `MainThread*Shape`
//!   `Gap` table (`GAP_DIGEST`, `GAP_COUNT`, `GAPS`, `Find_Gap`, `Gap_Shape`,
//!   `Gap_Known`).
//! - `Vine_RPC(<Rows>) -> String`: render Vine's generated `RPC.rs` under the
//!   fenced `Vine.md` header with the same shape `Handler` table only.
//! - `Vine_Module() -> String`: render Vine's generated `Module.rs` under the
//!   fenced `VineModule.md` header declaring `pub mod RPC`.
//! - `Vine_Proto(<Rows>) -> String`: render a deterministic proto3
//!   `Protocol.proto` under the fenced `VineProto.md` header with one
//!   `ExtHostRPC` service method per handler row named with the exact shape
//!   name, sorted by shape, plus the generic `RPCRequest`/`RPCResponse`
//!   envelopes.
//! - `MUST` render every table from the one `Rows::Struct` passed in; the
//!   handler digest is shared by Mountain and Vine.
//!
//! ## Limits
//!
//! - Rust output is formatted by `Hosted::Code::Pretty` (prettyplease); proto
//!   output is plain text because proto has no Rust formatter.
//! - Method rows are not emitted as proto RPCs; per-method `<Shape>__<method>`
//!   RPCs stay pruned.
//! - Does not probe the pre-render cache or write; `Fn::Fn` owns that through
//!   `Generator::CodegenEngine::Engine::Emit::Skip`.

/// Render Mountain's generated `RPC.rs`.
pub fn Mountain_RPC(Rows:&Rows::Struct) -> String {
	let Header = Hosted::Markdown::Block::FenceBody::Fn(include_str!("Rpc.md"));

	let Shape = Shape_Tokens(Rows);

	let Method = Method_Tokens(Rows);

	let Dispatch = Dispatch_Tokens(Rows);

	let Gap = Gap_Tokens(Rows);

	Hosted::Code::Pretty::Fn(
		quote! {
			#Shape
			#Method
			#Dispatch
			#Gap
		},
		&Header,
	)
}

/// Render Vine's generated `RPC.rs`.
pub fn Vine_RPC(Rows:&Rows::Struct) -> String {
	let Header =
		Hosted::Markdown::Block::FenceBody::Fn(include_str!("Vine.md"));

	Hosted::Code::Pretty::Fn(Shape_Tokens(Rows), &Header)
}

/// Render Vine's generated `Module.rs`.
pub fn Vine_Module() -> String {
	let Header =
		Hosted::Markdown::Block::FenceBody::Fn(include_str!("VineModule.md"));

	Hosted::Code::Pretty::Fn(
		quote! {
			/// Generated RPC handler rows for the `ExtHostRPC/*` surfaces.
			#[path = "RPC.rs"]
			pub mod RPC;
		},
		&Header,
	)
}

/// Render Vine's generated `Protocol.proto`.
pub fn Vine_Proto(Rows:&Rows::Struct) -> String {
	let Header =
		Hosted::Markdown::Block::FenceBody::Fn(include_str!("VineProto.md"));

	let mut Out = String::new();

	Out.push_str("syntax = \"proto3\";\n\n");

	Out.push_str(&Header);

	Out.push_str("\npackage Vine.Protocol;\n\n");

	Out.push_str("message RPCRequest {\n");

	Out.push_str("\tstring surface = 1;\n");

	Out.push_str("\tstring shape = 2;\n");

	Out.push_str("\tstring payload = 3;\n");

	Out.push_str("}\n\n");

	Out.push_str("message RPCResponse {\n");

	Out.push_str("\tstring payload = 1;\n");

	Out.push_str("\tstring error = 2;\n");

	Out.push_str("}\n\n");

	Out.push_str("service ExtHostRPC {\n");

	// Each handler row's proto declaration is independent; render the rows
	// concurrently on the shared Maintain pool and append in handler order so
	// the proto bytes equal a sequential pass.
	let Lines:Vec<String> =
		::Runtime::Pool::Ordered::Fn::Fn(&Rows.Handlers, |Row| {
			Ok::<_, ::Generator::Runtime::Error::Enum>(format!(
				"\t// {} ({})\n\trpc {}(RPCRequest) returns (RPCResponse);\n",
				Row.Surface, Row.Side, Row.Shape
			))
		})
		.unwrap_or_else(|_| {
			Rows.Handlers
				.iter()
				.map(|Row| {
					format!(
						"\t// {} ({})\n\trpc {}(RPCRequest) returns (RPCResponse);\n",
						Row.Surface, Row.Side, Row.Shape
					)
				})
				.collect()
		});

	for Line in Lines {
		Out.push_str(&Line);
	}

	Out.push_str("}\n");

	Out
}

fn Shape_Tokens(Rows:&Rows::Struct) -> TokenStream {
	let Digest = &Rows.Digests.Handler;

	let Count = Rows.Handlers.len();

	let Entries:Vec<TokenStream> = Rows
		.Handlers
		.iter()
		.map(|Row| {
			let (Surface, Shape, Side, Tile, Match, Provider, State) = (
				&Row.Surface,
				&Row.Shape,
				&Row.Side,
				&Row.Tile,
				&Row.Match,
				&Row.Provider,
				&Row.State,
			);

			quote! {
				Handler {
					Surface: #Surface,
					Shape: #Shape,
					Side: #Side,
					Tile: #Tile,
					Match: #Match,
					Provider: #Provider,
					State: #State,
				}
			}
		})
		.collect();

	quote! {
		/// One generated RPC handler row for an `ExtHostRPC/<Shape>` surface.
		#[allow(non_snake_case)]
		#[derive(Clone, Copy, Debug)]
		pub struct Handler {
			/// Exact surface name.
			pub Surface:&'static str,

			/// Shape segment after `ExtHostRPC/`.
			pub Shape:&'static str,

			/// Derived side (`MainThread`, `ExtHost` or `Other`).
			pub Side:&'static str,

			/// Tile id.
			pub Tile:&'static str,

			/// Match kind.
			pub Match:&'static str,

			/// Dispatch provider.
			pub Provider:&'static str,

			/// Row state (`Generated` or `Override`).
			pub State:&'static str,
		}

		/// Deterministic digest over the handler rows.
		pub const DIGEST:&str = #Digest;

		/// Number of generated RPC handler rows.
		pub const COUNT:usize = #Count;

		/// Generated RPC handler rows, sorted by `Surface`.
		pub const HANDLERS:&[Handler] = &[
			#(#Entries),*
		];

		/// Find the row for an exact `ExtHostRPC/<Shape>` surface.
		pub fn Find(Surface:&str) -> Option<&'static Handler> {
			HANDLERS.iter().find(|Each| Each.Surface == Surface)
		}

		/// Whether a row exists for an exact `ExtHostRPC/<Shape>` surface.
		pub fn Known(Surface:&str) -> bool {
			HANDLERS.iter().any(|Each| Each.Surface == Surface)
		}
	}
}

fn Method_Tokens(Rows:&Rows::Struct) -> TokenStream {
	let Digest = &Rows.Digests.Method;

	let Count = Rows.Methods.len();

	let Entries:Vec<TokenStream> = Rows
		.Methods
		.iter()
		.map(|Row| {
			let (Surface, Shape, Method_Name, Side) =
				(&Row.Surface, &Row.Shape, &Row.Method, &Row.Side);

			quote! {
				Method {
					Surface: #Surface,
					Shape: #Shape,
					Method: #Method_Name,
					Side: #Side,
				}
			}
		})
		.collect();

	quote! {
		/// One generated RPC method row for an
		/// `ExtHostRPC/<Shape>/$<method>` surface.
		#[allow(non_snake_case)]
		#[derive(Clone, Copy, Debug)]
		pub struct Method {
			/// Exact method surface name.
			pub Surface:&'static str,

			/// Shape segment after `ExtHostRPC/`.
			pub Shape:&'static str,

			/// Exact `$` method name.
			pub Method:&'static str,

			/// Derived side (`MainThread`, `ExtHost` or `Other`).
			pub Side:&'static str,
		}

		/// Deterministic digest over the method rows.
		pub const METHOD_DIGEST:&str = #Digest;

		/// Number of generated RPC method rows.
		pub const METHOD_COUNT:usize = #Count;

		/// Generated RPC method rows, sorted by `Surface`.
		pub const METHODS:&[Method] = &[
			#(#Entries),*
		];

		/// Find the row for an exact `ExtHostRPC/<Shape>/$<method>` surface.
		pub fn Find_Method(Surface:&str) -> Option<&'static Method> {
			METHODS.iter().find(|Each| Each.Surface == Surface)
		}

		/// Whether a row exists for an exact
		/// `ExtHostRPC/<Shape>/$<method>` surface.
		pub fn Method_Known(Surface:&str) -> bool {
			METHODS.iter().any(|Each| Each.Surface == Surface)
		}
	}
}

fn Dispatch_Tokens(Rows:&Rows::Struct) -> TokenStream {
	let Digest = &Rows.Digests.Dispatch;

	let Count = Rows.Dispatch.len();

	let Entries:Vec<TokenStream> = Rows
		.Dispatch
		.iter()
		.map(|Row| {
			let (Surface, Shape, Method_Name) =
				(&Row.Surface, &Row.Shape, &Row.Method);

			quote! {
				Dispatch {
					Surface: #Surface,
					Shape: #Shape,
					Method: #Method_Name,
				}
			}
		})
		.collect();

	quote! {
		/// One generated `MainThread*Shape` dispatch row.
		#[allow(non_snake_case)]
		#[derive(Clone, Copy, Debug)]
		pub struct Dispatch {
			/// Exact method surface name.
			pub Surface:&'static str,

			/// `MainThread*Shape` interface name.
			pub Shape:&'static str,

			/// Exact `$` method name.
			pub Method:&'static str,
		}

		/// Deterministic digest over the dispatch rows.
		pub const DISPATCH_DIGEST:&str = #Digest;

		/// Number of generated `MainThread*Shape` dispatch rows.
		pub const DISPATCH_COUNT:usize = #Count;

		/// Generated `MainThread*Shape` dispatch rows, sorted by `Surface`.
		pub const DISPATCH:&[Dispatch] = &[
			#(#Entries),*
		];

		/// Find the dispatch row for an exact
		/// `ExtHostRPC/<Shape>/$<method>` surface.
		pub fn Find_Dispatch(Surface:&str) -> Option<&'static Dispatch> {
			DISPATCH.iter().find(|Each| Each.Surface == Surface)
		}

		/// Find the dispatch row for a `MainThread*Shape` method pair.
		pub fn Dispatch_Method(
			Shape:&str,

			Method:&str,
		) -> Option<&'static Dispatch> {
			DISPATCH
				.iter()
				.find(|Each| Each.Shape == Shape && Each.Method == Method)
		}
	}
}

fn Gap_Tokens(Rows:&Rows::Struct) -> TokenStream {
	let Digest = &Rows.Digests.Gap;

	let Count = Rows.Gaps.len();

	let Entries:Vec<TokenStream> = Rows
		.Gaps
		.iter()
		.map(|Row| {
			let (Surface, Shape, Reason) =
				(&Row.Surface, &Row.Shape, &Row.Reason);

			quote! {
				Gap {
					Surface: #Surface,
					Shape: #Shape,
					Reason: #Reason,
				}
			}
		})
		.collect();

	quote! {
		/// One generated `MainThread*Shape` gap row for a resolved shape with
		/// no dispatch rows.
		#[allow(non_snake_case)]
		#[derive(Clone, Copy, Debug)]
		pub struct Gap {
			/// Exact shape surface name.
			pub Surface:&'static str,

			/// `MainThread*Shape` interface name.
			pub Shape:&'static str,

			/// Explicit gap reason (`EmptyShapeMethods`,
			/// `MissingShapeMethods` or `NoDispatchRows`).
			pub Reason:&'static str,
		}

		/// Deterministic digest over the gap rows.
		pub const GAP_DIGEST:&str = #Digest;

		/// Number of generated `MainThread*Shape` gap rows.
		pub const GAP_COUNT:usize = #Count;

		/// Generated `MainThread*Shape` gap rows, sorted by `Surface`.
		pub const GAPS:&[Gap] = &[
			#(#Entries),*
		];

		/// Find the gap row for an exact `ExtHostRPC/<Shape>` surface.
		pub fn Find_Gap(Surface:&str) -> Option<&'static Gap> {
			GAPS.iter().find(|Each| Each.Surface == Surface)
		}

		/// Find the gap row for a `MainThread*Shape` interface name.
		pub fn Gap_Shape(Shape:&str) -> Option<&'static Gap> {
			GAPS.iter().find(|Each| Each.Shape == Shape)
		}

		/// Whether a gap row exists for an exact `ExtHostRPC/<Shape>`
		/// surface.
		pub fn Gap_Known(Surface:&str) -> bool {
			GAPS.iter().any(|Each| Each.Surface == Surface)
		}
	}
}

use proc_macro2::TokenStream;
use quote::quote;

use super::Rows;

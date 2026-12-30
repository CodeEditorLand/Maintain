//! # CodegenSurface::Surface::Render: render Mountain's surface table, contract, index and override mirror
//!
//! ## Contract
//!
//! - `Surfaces(<Rows>) -> String`: render the generated `Surfaces.rs` under the
//!   fenced `Surfaces.md` header: the `Row` shape, the `SURFACES` table sorted
//!   by `Surface`, the `Handler` shape and the `NATIVE` handler table.
//! - `Contract() -> String`: render `Contract.rs` under the fenced
//!   `Contract.md` header: the `Surface` trait and the `Registry` backed by
//!   `Surfaces::SURFACES` and `Surfaces::NATIVE`.
//! - `Module() -> String`: render the slim `Module.rs` under the fenced
//!   `Module.md` header declaring `Contract`, `Surfaces` and `RPC`.
//! - `Override_Surfaces(<Rows>) -> String`: render the override `Surfaces.rs`
//!   under the fenced `OverrideSurfaces.md` header: the override `Row` shape
//!   and the `SURFACES` table sorted by `Surface`.
//! - `MUST` render every table from the one `Rows::Struct` passed in; the
//!   override rows and Native rows come from the same derivation as the
//!   generated rows.
//!
//! ## Limits
//!
//! - Rust output is formatted by `Hosted::Code::Pretty` (prettyplease).
//! - Row and arm `quote!` construction is intentionally serial: `proc_macro2::TokenStream`
//!   is `!Send`/`!Sync`, so token rows stay on the rendering thread; independent
//!   output files (`Surfaces`, `Contract`, `Module`, `Override_Surfaces`) are
//!   parallelized at the per-file `Output::Batch::Bytes` level in `Fn`.
//! - Does not emit `RPC.rs`; `CodegenProtocol::Protocol` renders it.
//! - Does not probe the pre-render cache or write; `Fn::Fn` owns that through
//!   `Generator::CodegenEngine::Engine::Emit::Skip`.

/// Render the generated surface table.
pub fn Surfaces(Rows:&Rows::Struct) -> String {
	let Header =
		Hosted::Markdown::Block::FenceBody::Fn(include_str!("Surfaces.md"));

	let SurfaceRows:Vec<TokenStream> = Rows
		.Generated
		.iter()
		.map(|Row| {
			let Surface = &Row.Surface;

			let Tile = &Row.Tile;

			let Match = &Row.Match;

			let Provider = &Row.Provider;

			let State = &Row.State;

			quote! {
				Row {
					Surface: #Surface,
					Tile: #Tile,
					Match: #Match,
					Provider: #Provider,
					State: #State,
				}
			}
		})
		.collect();

	let NativeRows:Vec<TokenStream> = Rows
		.Native
		.iter()
		.map(|Row| {
			let Surface = &Row.Surface;

			let Kind = &Row.Kind;

			let Args = &Row.Args;

			let Result = &Row.Result;

			quote! {
				Handler {
					Surface: #Surface,
					Kind: #Kind,
					Args: #Args,
					Result: #Result,
				}
			}
		})
		.collect();

	Hosted::Code::Pretty::Fn(
		quote! {
			/// One generated surface row: dispatch metadata for a surface.
			#[allow(non_snake_case)]
			#[derive(Clone, Copy, Debug)]
			pub struct Row {
				/// Matched VS Code surface.
				pub Surface:&'static str,

				/// Tile id.
				pub Tile:&'static str,

				/// Match kind.
				pub Match:&'static str,

				/// Dispatch provider (`Native`, `Relay`, `Discard`, or
				/// `Passthrough`).
				pub Provider:&'static str,

				/// Row state (`ProductTile` or `Override`).
				pub State:&'static str,
			}

			/// The single generated surface table, sorted by `Surface`.
			pub const SURFACES:&[Row] = &[
				#(#SurfaceRows),*
			];

			/// One generated Native handler entry: deterministic
			/// `(Surface, Args) -> Result` recorded from a parity shortcut.
			#[allow(non_snake_case)]
			#[derive(Clone, Copy, Debug)]
			pub struct Handler {
				/// Native surface name.
				pub Surface:&'static str,

				/// Handler kind (`handler`, `grammar`, `default` or `pure`).
				pub Kind:&'static str,

				/// Recorded call arguments sample.
				pub Args:&'static str,

				/// Recorded call result sample.
				pub Result:&'static str,
			}

			/// The generated Native handler table, sorted by `Surface` then
			/// `Args`.
			pub const NATIVE:&[Handler] = &[
				#(#NativeRows),*
			];
		},
		&Header,
	)
}

/// Render the generated surface contract and registry.
pub fn Contract() -> String {
	let Header =
		Hosted::Markdown::Block::FenceBody::Fn(include_str!("Contract.md"));

	Hosted::Code::Pretty::Fn(
		quote! {
			/// Generic surface contract implemented by every generated tile
			/// and authored override.
			#[allow(non_snake_case)]
			pub trait Surface {
				/// Tile id.
				const TILE:&'static str;

				/// Matched VS Code surface.
				const SURFACE:&'static str;

				/// Handle a call against this surface.
				fn Handle(&self, Args:&str) -> Result<String, String>;
			}

			/// Registry backed by the generated row table.
			pub struct Registry;

			#[allow(non_snake_case)]
			impl Registry {
				/// Row table derived from `Surfaces::SURFACES`.
				pub const TABLE:&'static [super::Surfaces::Row] =
					super::Surfaces::SURFACES;

				/// Find the row for `Surface`.
				pub fn Find(
					Surface:&str,
				) -> Option<&'static super::Surfaces::Row> {
					Self::TABLE.iter().find(|Row| Row.Surface == Surface)
				}

				/// Replay a `Native` call through the generated handler
				/// table keyed by `(Surface, Args)`.
				pub fn Native(
					Surface:&str,

					Args:&str,
				) -> Result<String, String> {
					let mut Matches = super::Surfaces::NATIVE
						.iter()
						.filter(|Item| {
							Item.Surface == Surface && Item.Args == Args
						});

					let Some(First) = Matches.next() else {
						return Err("Native_Miss".to_string());
					};

					if Matches.next().is_some() {
						return Err("Native_Ambiguous".to_string());
					}

					Ok(First.Result.to_string())
				}

				/// Dispatch to the provider recorded for `Surface` in
				/// `Surfaces.rs`.
				pub fn Handle(
					Surface:&str,

					Args:&str,
				) -> Result<String, String> {
					let Some(Row) = Self::Find(Surface) else {
						return Err(format!("Unknown_Surface:{}", Surface));
					};

					match (Row.Provider, Row.State) {
						("Native", _) => Self::Native(Surface, Args),
						("Relay", _) => Err(format!("Relay:{}", Surface)),
						("Discard", _) => Ok(String::new()),
						(_, _) => Err(format!("Passthrough:{}", Surface)),
					}
				}
			}
		},
		&Header,
	)
}

/// Render the slim generated module index.
pub fn Module() -> String {
	let Header =
		Hosted::Markdown::Block::FenceBody::Fn(include_str!("Module.md"));

	Hosted::Code::Pretty::Fn(
		quote! {
			#[path = "Contract.rs"]
			pub mod Contract;

			#[path = "Surfaces.rs"]
			pub mod Surfaces;

			/// Generated RPC handler rows for `ExtHostRPC/*` surfaces.
			#[path = "RPC.rs"]
			pub mod RPC;
		},
		&Header,
	)
}

/// Render the authored override surface table.
pub fn Override_Surfaces(Rows:&Rows::Struct) -> String {
	let Header = Hosted::Markdown::Block::FenceBody::Fn(include_str!(
		"OverrideSurfaces.md"
	));

	let SurfaceRows:Vec<TokenStream> = Rows
		.Overrides
		.iter()
		.map(|Row| {
			let Surface = &Row.Surface;

			let Tile = &Row.Tile;

			let Match = &Row.Match;

			let Provider = &Row.Provider;

			let State = &Row.State;

			quote! {
				Row {
					Surface: #Surface,
					Tile: #Tile,
					Match: #Match,
					Provider: #Provider,
					State: #State,
				}
			}
		})
		.collect();

	Hosted::Code::Pretty::Fn(
		quote! {
			/// One emitted surface row.
			pub struct Row {
				/// Surface name.
				pub Surface:&'static str,

				/// Tile id.
				pub Tile:&'static str,

				/// Match kind.
				pub Match:&'static str,

				/// Provider kind.
				pub Provider:&'static str,

				/// Emission state.
				pub State:&'static str,
			}

			/// Emitted surface rows, sorted by surface.
			pub const SURFACES:&[Row] = &[
				#(#SurfaceRows),*
			];
		},
		&Header,
	)
}

use proc_macro2::TokenStream;
use quote::quote;

use super::Rows;

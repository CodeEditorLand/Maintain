//! # CodegenSurface::Surface::Render: render Mountain's surface table, contract, index and override mirror
//!
//! ## Contract
//!
//! - `Surfaces(<Rows>) -> String`: render the generated `Surfaces.rs` under the
//!   fenced `Surfaces.md` header: the public `Row` shape and `SURFACES` table
//!   sorted by `Surface`, the `Handler` shape and the `NATIVE` handler table,
//!   backed by one shared `STRINGS` pool, packed `u16` columns and const
//!   builders so no per-row struct literal repeats a string.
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
//! - `Surfaces` pretty-prints its public declarations through
//!   `Hosted::Code::Pretty` and emits the compact table text deterministically;
//!   other outputs are formatted by prettyplease.
//! - Row and arm `quote!` construction is intentionally serial: `proc_macro2::TokenStream`
//!   is `!Send`/`!Sync`, so token rows stay on the rendering thread; independent
//!   output files (`Surfaces`, `Contract`, `Module`, `Override_Surfaces`) are
//!   parallelized at the per-file `Output::Batch::Bytes` level in `Fn`.
//! - Does not emit `RPC.rs`; `CodegenProtocol::Protocol` renders it.
//! - Does not probe the pre-render cache or write; `Fn::Fn` owns that through
//!   `Generator::Codegen::Engine::Emit::Skip`.

/// Render the generated surface table.
pub fn Surfaces(Rows:&Rows::Struct) -> String {
	let Header =
		Hosted::Markdown::Block::FenceBody::Fn(include_str!("Surfaces.md"));

	let mut Text = Hosted::Code::Pretty::Fn(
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
			pub const SURFACES:&[Row] = &Build_Surfaces();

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
			pub const NATIVE:&[Handler] = &Build_Native();
		},
		&Header,
	);

	Text.push_str(&Tables(Rows));

	Text
}

/// Render the compact pooled tables and const builders for `Surfaces.rs`.
fn Tables(Rows:&Rows::Struct) -> String {
	let mut Text = String::new();

	let mut Pool:Vec<&str> = Vec::new();

	let mut Surface_Surface:Vec<u16> = Vec::new();
	let mut Surface_Tile:Vec<u16> = Vec::new();
	let mut Surface_Match:Vec<u16> = Vec::new();
	let mut Surface_Provider:Vec<u16> = Vec::new();
	let mut Surface_State:Vec<u16> = Vec::new();
	let mut Native_Surface:Vec<u16> = Vec::new();
	let mut Native_Kind:Vec<u16> = Vec::new();
	let mut Native_Args:Vec<u16> = Vec::new();
	let mut Native_Result:Vec<u16> = Vec::new();

	for Row in &Rows.Generated {
		Surface_Surface.push(Intern(&mut Pool, &Row.Surface));
		Surface_Tile.push(Intern(&mut Pool, &Row.Tile));
		Surface_Match.push(Intern(&mut Pool, &Row.Match));
		Surface_Provider.push(Intern(&mut Pool, &Row.Provider));
		Surface_State.push(Intern(&mut Pool, &Row.State));
	}

	for Row in &Rows.Native {
		Native_Surface.push(Intern(&mut Pool, &Row.Surface));
		Native_Kind.push(Intern(&mut Pool, &Row.Kind));
		Native_Args.push(Intern(&mut Pool, &Row.Args));
		Native_Result.push(Intern(&mut Pool, &Row.Result));
	}

	let Candidate_Count = Rows
		.Generated
		.iter()
		.filter(|Row| Row.State == "Generated")
		.count();

	let _ = write!(
		Text,
		"\n/// Number of generated surface rows.\nconst SURFACE_COUNT: usize = {}usize;\n\n",
		Rows.Generated.len()
	);

	let _ = write!(
		Text,
		"/// Number of generated Native handler rows.\nconst NATIVE_COUNT: usize = {}usize;\n\n",
		Rows.Native.len()
	);

	let _ = write!(
		Text,
		"/// Number of generated surface rows whose state is `Generated`.\nconst SURFACE_CANDIDATE_COUNT: usize = {}usize;\n\n",
		Candidate_Count
	);

	Text.push_str(
		"/// Shared surface string pool.\nconst STRINGS: &[&'static str] = &[\n"
	);

	for Value in &Pool {
		let _ = write!(Text, "\t{},\n", RustString(Value));
	}

	Text.push_str("];\n\n");

	Push_Column(&mut Text, "SURFACE_SURFACE", &Surface_Surface);
	Push_Column(&mut Text, "SURFACE_TILE", &Surface_Tile);
	Push_Column(&mut Text, "SURFACE_MATCH", &Surface_Match);
	Push_Column(&mut Text, "SURFACE_PROVIDER", &Surface_Provider);
	Push_Column(&mut Text, "SURFACE_STATE", &Surface_State);
	Push_Column(&mut Text, "NATIVE_SURFACE", &Native_Surface);
	Push_Column(&mut Text, "NATIVE_KIND", &Native_Kind);
	Push_Column(&mut Text, "NATIVE_ARGS", &Native_Args);
	Push_Column(&mut Text, "NATIVE_RESULT", &Native_Result);

	Text.push_str("const fn Text(Pool: &[&'static str], Column: &[u16], Index: usize) -> &'static str {\n\tPool[Column[Index] as usize]\n}\n\n");

	Text.push_str("const fn Build_Surfaces() -> [Row; SURFACE_COUNT] {\n");
	Text.push_str("\tlet mut Rows: [Row; SURFACE_COUNT] = [Row {\n\t\tSurface: \"\",\n\t\tTile: \"\",\n\t\tMatch: \"\",\n\t\tProvider: \"\",\n\t\tState: \"\",\n\t}; SURFACE_COUNT];\n\n");
	Text.push_str("\tlet mut Index = 0usize;\n\n\twhile Index < SURFACE_COUNT {\n\t\tRows[Index] = Row {\n\t\t\tSurface: Text(STRINGS, SURFACE_SURFACE, Index),\n\t\t\tTile: Text(STRINGS, SURFACE_TILE, Index),\n\t\t\tMatch: Text(STRINGS, SURFACE_MATCH, Index),\n\t\t\tProvider: Text(STRINGS, SURFACE_PROVIDER, Index),\n\t\t\tState: Text(STRINGS, SURFACE_STATE, Index),\n\t\t};\n\n\t\tIndex += 1;\n\t}\n\n\tRows\n}\n\n");
	Text.push_str("const fn Build_Native() -> [Handler; NATIVE_COUNT] {\n");
	Text.push_str("\tlet mut Rows: [Handler; NATIVE_COUNT] = [Handler {\n\t\tSurface: \"\",\n\t\tKind: \"\",\n\t\tArgs: \"\",\n\t\tResult: \"\",\n\t}; NATIVE_COUNT];\n\n");
	Text.push_str("\tlet mut Index = 0usize;\n\n\twhile Index < NATIVE_COUNT {\n\t\tRows[Index] = Handler {\n\t\t\tSurface: Text(STRINGS, NATIVE_SURFACE, Index),\n\t\t\tKind: Text(STRINGS, NATIVE_KIND, Index),\n\t\t\tArgs: Text(STRINGS, NATIVE_ARGS, Index),\n\t\t\tResult: Text(STRINGS, NATIVE_RESULT, Index),\n\t\t};\n\n\t\tIndex += 1;\n\t}\n\n\tRows\n}\n");

	Text
}

/// Emit one packed `u16` column constant.
fn Push_Column(Text:&mut String, Name:&str, Values:&[u16]) {
	let _ = write!(
		Text,
		"/// Packed column {Name} in row order.\nconst {Name}: &[u16] = &[\n"
	);

	for Chunk in Values.chunks(16) {
		let Line:Vec<String> =
			Chunk.iter().map(|Each| Each.to_string()).collect();

		let _ = write!(Text, "\t{},\n", Line.join(", "));
	}

	Text.push_str("];\n\n");
}

/// Quote and escape one Rust string literal.
fn RustString(Text:&str) -> String {
	format!("\"{}\"", Hosted::Escape::Rust::Fn(Text))
}

/// Intern one string into the shared pool and return its `u16` index.
fn Intern<'a>(Pool:&mut Vec<&'a str>, Value:&'a str) -> u16 {
	if let Some(Index) = Pool.iter().position(|Each| *Each == Value) {
		return Index as u16;
	}

	Pool.push(Value);

	(Pool.len() - 1) as u16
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

#[cfg(test)]
mod Tests {
	use super::*;

	use super::super::Row::{NativeRow, SurfaceRow};

	use super::super::Rows::{Digests, Struct as Rows_Struct};

	fn Surface_Row(
		Surface:&str,
		Tile:&str,
		Match:&str,
		Provider:&str,
		State:&str,
	) -> SurfaceRow {
		SurfaceRow {
			Surface:Surface.to_string(),
			Tile:Tile.to_string(),
			Match:Match.to_string(),
			Provider:Provider.to_string(),
			State:State.to_string(),
		}
	}

	fn Native_Row(
		Surface:&str,
		Kind:&str,
		Args:&str,
		Result:&str,
	) -> NativeRow {
		NativeRow {
			Surface:Surface.to_string(),
			Kind:Kind.to_string(),
			Args:Args.to_string(),
			Result:Result.to_string(),
		}
	}

	#[test]
	fn Renders_Compact_Pooled_Surface_Tables() {
		let Rows = Rows_Struct {
			Generated:vec![
				Surface_Row(
					"ExtHostRPC/AlphaShape",
					"Mountain/ExtHostRPC/AlphaShape",
					"exact",
					"Passthrough",
					"ProductTile",
				),
				Surface_Row(
					"VSCodeAPI/window/alpha",
					"Mountain/VSCodeAPI/window/alpha",
					"exact",
					"Native",
					"ProductTile",
				),
			],
			Overrides:Vec::new(),
			Native:vec![
				Native_Row(
					"VSCodeAPI/window/alpha",
					"pure",
					"[\"water\"]",
					"\"alpha\"",
				),
				Native_Row(
					"VSCodeAPI/window/alpha",
					"pure",
					"[]",
					"{}",
				),
			],
			Digests:Digests {
				Generated:"digest-generated".to_string(),
				Override:"digest-override".to_string(),
				Native:"digest-native".to_string(),
			},
		};

		let Text = Surfaces(&Rows);

		assert!(Text.starts_with("//! # Generated::Surfaces"));

		assert!(Text.contains("pub const SURFACES: &[Row] = &Build_Surfaces();"));

		assert!(Text.contains("pub const NATIVE: &[Handler] = &Build_Native();"));

		assert!(Text.contains("const STRINGS: &[&'static str] = &["));

		assert!(Text.contains("const SURFACE_COUNT: usize = 2usize;"));

		assert!(Text.contains("const NATIVE_COUNT: usize = 2usize;"));

		assert!(Text.contains("const SURFACE_CANDIDATE_COUNT: usize = 0usize;"));

		assert!(Text.contains("const SURFACE_SURFACE: &[u16] = &["));

		assert!(Text.contains("const fn Build_Surfaces() -> [Row; SURFACE_COUNT] {"));

		assert!(Text.contains("const fn Build_Native() -> [Handler; NATIVE_COUNT] {"));

		assert!(!Text.contains("Surface: \"ExtHostRPC/AlphaShape\""));

		assert_eq!(Text.matches("\t\"VSCodeAPI/window/alpha\",\n").count(), 1);

		assert_eq!(
			Decode(&Text),
			(
				vec![
					(
						"ExtHostRPC/AlphaShape".to_string(),
						"Mountain/ExtHostRPC/AlphaShape".to_string(),
						"exact".to_string(),
						"Passthrough".to_string(),
						"ProductTile".to_string(),
					),
					(
						"VSCodeAPI/window/alpha".to_string(),
						"Mountain/VSCodeAPI/window/alpha".to_string(),
						"exact".to_string(),
						"Native".to_string(),
						"ProductTile".to_string(),
					),
				],
				vec![
					(
						"VSCodeAPI/window/alpha".to_string(),
						"pure".to_string(),
						"[\"water\"]".to_string(),
						"\"alpha\"".to_string(),
					),
					(
						"VSCodeAPI/window/alpha".to_string(),
						"pure".to_string(),
						"[]".to_string(),
						"{}".to_string(),
					),
				],
			)
		);
	}

	/// Decode the compact surface and Native tables back into row tuples.
	fn Decode(
		Text:&str,
	) -> (
		Vec<(String, String, String, String, String)>,
		Vec<(String, String, String, String)>,
	) {
		let Between = |Start:&str, End:&str| -> String {
			let From = Text.find(Start).expect("start marker") + Start.len();

			let Rest = &Text[From..];

			let To = Rest.find(End).expect("end marker");

			Rest[..To].to_string()
		};

		let Strings:Vec<String> = Between(
			"const STRINGS: &[&'static str] = &[",
			"];",
		)
		.lines()
		.map(str::trim)
		.filter(|Line| !Line.is_empty())
		.map(|Line| {
			serde_json::from_str::<String>(Line.trim_end_matches(','))
				.expect("pool string")
		})
		.collect();

		let Column = |Name:&str| -> Vec<usize> {
			Between(&format!("const {Name}: &[u16] = &["), "];")
				.split(|Character:char| !Character.is_ascii_digit())
				.filter(|Part| !Part.is_empty())
				.map(|Part| Part.parse::<usize>().expect("column index"))
				.collect()
		};

		let Surface_Surface = Column("SURFACE_SURFACE");
		let Surface_Tile = Column("SURFACE_TILE");
		let Surface_Match = Column("SURFACE_MATCH");
		let Surface_Provider = Column("SURFACE_PROVIDER");
		let Surface_State = Column("SURFACE_STATE");
		let Native_Surface = Column("NATIVE_SURFACE");
		let Native_Kind = Column("NATIVE_KIND");
		let Native_Args = Column("NATIVE_ARGS");
		let Native_Result = Column("NATIVE_RESULT");

		let Rows = Surface_Surface
			.iter()
			.enumerate()
			.map(|(Index, Surface)| {
				(
					Strings[*Surface].clone(),
					Strings[Surface_Tile[Index]].clone(),
					Strings[Surface_Match[Index]].clone(),
					Strings[Surface_Provider[Index]].clone(),
					Strings[Surface_State[Index]].clone(),
				)
			})
			.collect();

		let Handlers = Native_Surface
			.iter()
			.enumerate()
			.map(|(Index, Surface)| {
				(
					Strings[*Surface].clone(),
					Strings[Native_Kind[Index]].clone(),
					Strings[Native_Args[Index]].clone(),
					Strings[Native_Result[Index]].clone(),
				)
			})
			.collect();

		(Rows, Handlers)
	}
}

use std::fmt::Write as _;

use proc_macro2::TokenStream;
use quote::quote;

use super::Rows;

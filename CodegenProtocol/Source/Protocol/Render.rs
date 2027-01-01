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
//!   `Gap_Known`). All four tables share one private `STRINGS` pool and packed
//!   `u16` columns decoded by const builders, so the public row structs,
//!   constants, digests, counts and sorted slices stay unchanged while no
//!   per-row struct literal repeats a string; lookups binary-search the sorted
//!   slices.
//! - `Vine_RPC(<Rows>) -> String`: render Vine's generated `RPC.rs` under the
//!   fenced `Vine.md` header with the same compact shape `Handler` table only.
//! - `Vine_Module() -> String`: render Vine's generated `Module.rs` under the
//!   fenced `VineModule.md` header declaring `pub mod RPC`.
//! - `Vine_Proto(<Rows>) -> String`: render a deterministic proto3
//!   `Protocol.proto` under the fenced `VineProto.md` header with one
//!   `ExtHostRPC` service method per handler row named with the exact shape
//!   name, sorted by shape, plus the generic `RPCRequest`/`RPCResponse`
//!   envelopes.
//! - `MUST` render every table from the one `Rows::ProtocolRows` passed in; the
//!   handler digest is shared by Mountain and Vine.
//!
//! ## Limits
//!
//! - Rust output is formatted by `Hosted::Code::Pretty` (prettyplease); proto
//!   output is plain text because proto has no Rust formatter.
//! - Method rows are not emitted as proto RPCs; per-method `<Shape>__<method>`
//!   RPCs stay pruned.
//! - Does not probe the pre-render cache or write; `Fn::Fn` owns that through
//!   `Generator::Codegen::Engine::Emit::Skip`.

/// Render Mountain's generated `RPC.rs`.
pub fn Mountain_RPC(Rows: &Rows::ProtocolRows) -> String {
	let Header = Hosted::Markdown::Block::FenceBody::Fn(include_str!("Rpc.md"));

	let mut Pool = Pool::New();

	let Shape = Shape_Tokens(Rows, &mut Pool);

	let Method = Method_Tokens(Rows, &mut Pool);

	let Dispatch = Dispatch_Tokens(Rows, &mut Pool);

	let Gap = Gap_Tokens(Rows, &mut Pool);

	let Strings = Pool_Tokens(&Pool);

	Hosted::Code::Pretty::Fn(
		quote! {
			#Strings
			#Shape
			#Method
			#Dispatch
			#Gap
		},
		&Header,
	)
}

/// Render Vine's generated `RPC.rs`.
pub fn Vine_RPC(Rows: &Rows::ProtocolRows) -> String {
	let Header =
		Hosted::Markdown::Block::FenceBody::Fn(include_str!("Vine.md"));

	let mut Pool = Pool::New();

	let Shape = Shape_Tokens(Rows, &mut Pool);

	let Strings = Pool_Tokens(&Pool);

	Hosted::Code::Pretty::Fn(quote! { #Strings #Shape }, &Header)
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
pub fn Vine_Proto(Rows: &Rows::ProtocolRows) -> String {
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
	let Lines: Vec<String> =
		::Runtime::Pool::Ordered::Fn::Fn(&Rows.Handlers, |Row| {
			Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(format!(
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

/// Shared string pool for one rendered RPC file.
struct Pool {
	Entries: Vec<String>,
}

impl Pool {
	fn New() -> Self { Pool { Entries: Vec::new() } }

	fn Intern(&mut self, Value: &str) -> u16 {
		if let Some(Index) = self.Entries.iter().position(|Each| Each == Value)
		{
			return Index as u16;
		}

		let Index = self.Entries.len();

		assert!(
			Index <= u16::MAX as usize,
			"RPC string pool exceeds u16 column indices"
		);

		self.Entries.push(Value.to_string());

		Index as u16
	}
}

/// Emit the shared pool and its `Text` column reader.
fn Pool_Tokens(Pool: &Pool) -> TokenStream {
	let Strings: Vec<TokenStream> = Pool
		.Entries
		.iter()
		.map(|Each| {
			let Each = Each.as_str();

			quote! { #Each }
		})
		.collect();

	quote! {
		/// Shared string pool for all generated RPC tables.
		const STRINGS:&[&'static str] = &[#(#Strings),*];

		/// Read one pooled string by row and packed column.
		const fn Text(
			Pool:&[&'static str],

			Column:&[u16],

			Index:usize,
		) -> &'static str {
			Pool[Column[Index] as usize]
		}
	}
}

/// Emit one packed string-pool column constant.
fn Column_Tokens(Name: &str, Values: &[u16]) -> TokenStream {
	let Name = Ident::new(Name, Span::call_site());

	let Values: Vec<TokenStream> = Values
		.iter()
		.map(|Each| {
			let Each = Literal::u16_unsuffixed(*Each);

			quote! { #Each }
		})
		.collect();

	quote! {
		/// Packed string-pool column in row order.
		const #Name:&[u16] = &[#(#Values),*];
	}
}

fn Shape_Tokens(Rows: &Rows::ProtocolRows, Pool: &mut Pool) -> TokenStream {
	let Digest = &Rows.Digests.Handler;

	let Count = Rows.Handlers.len();

	let mut Surfaces: Vec<u16> = Vec::with_capacity(Count);

	let mut Shapes: Vec<u16> = Vec::with_capacity(Count);

	let mut Sides: Vec<u16> = Vec::with_capacity(Count);

	let mut Tiles: Vec<u16> = Vec::with_capacity(Count);

	let mut Matches: Vec<u16> = Vec::with_capacity(Count);

	let mut Providers: Vec<u16> = Vec::with_capacity(Count);

	let mut States: Vec<u16> = Vec::with_capacity(Count);

	for Row in &Rows.Handlers {
		Surfaces.push(Pool.Intern(&Row.Surface));

		Shapes.push(Pool.Intern(&Row.Shape));

		Sides.push(Pool.Intern(&Row.Side));

		Tiles.push(Pool.Intern(&Row.Tile));

		Matches.push(Pool.Intern(&Row.Match));

		Providers.push(Pool.Intern(&Row.Provider));

		States.push(Pool.Intern(&Row.State));
	}

	let Columns = vec![
		Column_Tokens("HANDLER_SURFACE", &Surfaces),
		Column_Tokens("HANDLER_SHAPE", &Shapes),
		Column_Tokens("HANDLER_SIDE", &Sides),
		Column_Tokens("HANDLER_TILE", &Tiles),
		Column_Tokens("HANDLER_MATCH", &Matches),
		Column_Tokens("HANDLER_PROVIDER", &Providers),
		Column_Tokens("HANDLER_STATE", &States),
	];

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

		#(#Columns)*

		const fn Build_Handlers() -> [Handler; #Count] {
			let mut Rows:[Handler; #Count] = [Handler {
				Surface:"",

				Shape:"",

				Side:"",

				Tile:"",

				Match:"",

				Provider:"",

				State:"",
			}; #Count];

			let mut Index = 0usize;

			while Index < #Count {
				Rows[Index] = Handler {
					Surface:Text(STRINGS, HANDLER_SURFACE, Index),

					Shape:Text(STRINGS, HANDLER_SHAPE, Index),

					Side:Text(STRINGS, HANDLER_SIDE, Index),

					Tile:Text(STRINGS, HANDLER_TILE, Index),

					Match:Text(STRINGS, HANDLER_MATCH, Index),

					Provider:Text(STRINGS, HANDLER_PROVIDER, Index),

					State:Text(STRINGS, HANDLER_STATE, Index),
				};

				Index += 1;
			}

			Rows
		}

		/// Generated RPC handler rows, sorted by `Surface`.
		pub const HANDLERS:&[Handler] = &Build_Handlers();

		/// Find the row for an exact `ExtHostRPC/<Shape>` surface.
		pub fn Find(Surface:&str) -> Option<&'static Handler> {
			HANDLERS
				.binary_search_by(|Each| Each.Surface.cmp(Surface))
				.ok()
				.map(|Index| &HANDLERS[Index])
		}

		/// Whether a row exists for an exact `ExtHostRPC/<Shape>` surface.
		pub fn Known(Surface:&str) -> bool {
			HANDLERS
				.binary_search_by(|Each| Each.Surface.cmp(Surface))
				.is_ok()
		}
	}
}

fn Method_Tokens(Rows: &Rows::ProtocolRows, Pool: &mut Pool) -> TokenStream {
	let Digest = &Rows.Digests.Method;

	let Count = Rows.Methods.len();

	let mut Surfaces: Vec<u16> = Vec::with_capacity(Count);

	let mut Shapes: Vec<u16> = Vec::with_capacity(Count);

	let mut Methods: Vec<u16> = Vec::with_capacity(Count);

	let mut Sides: Vec<u16> = Vec::with_capacity(Count);

	for Row in &Rows.Methods {
		Surfaces.push(Pool.Intern(&Row.Surface));

		Shapes.push(Pool.Intern(&Row.Shape));

		Methods.push(Pool.Intern(&Row.Method));

		Sides.push(Pool.Intern(&Row.Side));
	}

	let Columns = vec![
		Column_Tokens("METHOD_SURFACE", &Surfaces),
		Column_Tokens("METHOD_SHAPE", &Shapes),
		Column_Tokens("METHOD_METHOD", &Methods),
		Column_Tokens("METHOD_SIDE", &Sides),
	];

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

		#(#Columns)*

		const fn Build_Methods() -> [Method; #Count] {
			let mut Rows:[Method; #Count] = [Method {
				Surface:"",

				Shape:"",

				Method:"",

				Side:"",
			}; #Count];

			let mut Index = 0usize;

			while Index < #Count {
				Rows[Index] = Method {
					Surface:Text(STRINGS, METHOD_SURFACE, Index),

					Shape:Text(STRINGS, METHOD_SHAPE, Index),

					Method:Text(STRINGS, METHOD_METHOD, Index),

					Side:Text(STRINGS, METHOD_SIDE, Index),
				};

				Index += 1;
			}

			Rows
		}

		/// Generated RPC method rows, sorted by `Surface`.
		pub const METHODS:&[Method] = &Build_Methods();

		/// Find the row for an exact `ExtHostRPC/<Shape>/$<method>` surface.
		pub fn Find_Method(Surface:&str) -> Option<&'static Method> {
			METHODS
				.binary_search_by(|Each| Each.Surface.cmp(Surface))
				.ok()
				.map(|Index| &METHODS[Index])
		}

		/// Whether a row exists for an exact
		/// `ExtHostRPC/<Shape>/$<method>` surface.
		pub fn Method_Known(Surface:&str) -> bool {
			METHODS
				.binary_search_by(|Each| Each.Surface.cmp(Surface))
				.is_ok()
		}
	}
}

fn Dispatch_Tokens(Rows: &Rows::ProtocolRows, Pool: &mut Pool) -> TokenStream {
	let Digest = &Rows.Digests.Dispatch;

	let Count = Rows.Dispatch.len();

	let mut Surfaces: Vec<u16> = Vec::with_capacity(Count);

	let mut Shapes: Vec<u16> = Vec::with_capacity(Count);

	let mut Methods: Vec<u16> = Vec::with_capacity(Count);

	for Row in &Rows.Dispatch {
		Surfaces.push(Pool.Intern(&Row.Surface));

		Shapes.push(Pool.Intern(&Row.Shape));

		Methods.push(Pool.Intern(&Row.Method));
	}

	let Columns = vec![
		Column_Tokens("DISPATCH_SURFACE", &Surfaces),
		Column_Tokens("DISPATCH_SHAPE", &Shapes),
		Column_Tokens("DISPATCH_METHOD", &Methods),
	];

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

		#(#Columns)*

		const fn Build_Dispatch() -> [Dispatch; #Count] {
			let mut Rows:[Dispatch; #Count] = [Dispatch {
				Surface:"",

				Shape:"",

				Method:"",
			}; #Count];

			let mut Index = 0usize;

			while Index < #Count {
				Rows[Index] = Dispatch {
					Surface:Text(STRINGS, DISPATCH_SURFACE, Index),

					Shape:Text(STRINGS, DISPATCH_SHAPE, Index),

					Method:Text(STRINGS, DISPATCH_METHOD, Index),
				};

				Index += 1;
			}

			Rows
		}

		/// Generated `MainThread*Shape` dispatch rows, sorted by `Surface`.
		pub const DISPATCH:&[Dispatch] = &Build_Dispatch();

		/// Find the dispatch row for an exact
		/// `ExtHostRPC/<Shape>/$<method>` surface.
		pub fn Find_Dispatch(Surface:&str) -> Option<&'static Dispatch> {
			DISPATCH
				.binary_search_by(|Each| Each.Surface.cmp(Surface))
				.ok()
				.map(|Index| &DISPATCH[Index])
		}

		/// Find the dispatch row for a `MainThread*Shape` method pair.
		pub fn Dispatch_Method(
			Shape:&str,

			Method:&str,
		) -> Option<&'static Dispatch> {
			DISPATCH
				.binary_search_by(|Each| {
					Each.Shape.cmp(Shape).then_with(|| Each.Method.cmp(Method))
				})
				.ok()
				.map(|Index| &DISPATCH[Index])
		}
	}
}

fn Gap_Tokens(Rows: &Rows::ProtocolRows, Pool: &mut Pool) -> TokenStream {
	let Digest = &Rows.Digests.Gap;

	let Count = Rows.Gaps.len();

	let mut Surfaces: Vec<u16> = Vec::with_capacity(Count);

	let mut Shapes: Vec<u16> = Vec::with_capacity(Count);

	let mut Reasons: Vec<u16> = Vec::with_capacity(Count);

	for Row in &Rows.Gaps {
		Surfaces.push(Pool.Intern(&Row.Surface));

		Shapes.push(Pool.Intern(&Row.Shape));

		Reasons.push(Pool.Intern(&Row.Reason));
	}

	let Columns = vec![
		Column_Tokens("GAP_SURFACE", &Surfaces),
		Column_Tokens("GAP_SHAPE", &Shapes),
		Column_Tokens("GAP_REASON", &Reasons),
	];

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

		#(#Columns)*

		const fn Build_Gaps() -> [Gap; #Count] {
			let mut Rows:[Gap; #Count] = [Gap {
				Surface:"",

				Shape:"",

				Reason:"",
			}; #Count];

			let mut Index = 0usize;

			while Index < #Count {
				Rows[Index] = Gap {
					Surface:Text(STRINGS, GAP_SURFACE, Index),

					Shape:Text(STRINGS, GAP_SHAPE, Index),

					Reason:Text(STRINGS, GAP_REASON, Index),
				};

				Index += 1;
			}

			Rows
		}

		/// Generated `MainThread*Shape` gap rows, sorted by `Surface`.
		pub const GAPS:&[Gap] = &Build_Gaps();

		/// Find the gap row for an exact `ExtHostRPC/<Shape>` surface.
		pub fn Find_Gap(Surface:&str) -> Option<&'static Gap> {
			GAPS
				.binary_search_by(|Each| Each.Surface.cmp(Surface))
				.ok()
				.map(|Index| &GAPS[Index])
		}

		/// Find the gap row for a `MainThread*Shape` interface name.
		pub fn Gap_Shape(Shape:&str) -> Option<&'static Gap> {
			GAPS
				.binary_search_by(|Each| Each.Shape.cmp(Shape))
				.ok()
				.map(|Index| &GAPS[Index])
		}

		/// Whether a gap row exists for an exact `ExtHostRPC/<Shape>`
		/// surface.
		pub fn Gap_Known(Surface:&str) -> bool {
			GAPS
				.binary_search_by(|Each| Each.Surface.cmp(Surface))
				.is_ok()
		}
	}
}

#[cfg(test)]
mod Tests {
	use super::{
		super::{
			Row::{DispatchRow, GapRow, HandlerRow, MethodRow},
			Rows::{Digests, ProtocolRows as Rows_Struct},
		},
		*,
	};

	fn Rows() -> Rows_Struct {
		Rows_Struct {
			Handlers: vec![
				HandlerRow {
					Surface: "ExtHostRPC/AlphaShape".to_string(),

					Shape: "AlphaShape".to_string(),

					Side: "ExtHost".to_string(),

					Tile: "Mountain/ExtHostRPC/AlphaShape".to_string(),

					Match: "exact".to_string(),

					Provider: "Passthrough".to_string(),

					State: "ProductTile".to_string(),
				},
				HandlerRow {
					Surface: "ExtHostRPC/MainThreadBetaShape".to_string(),

					Shape: "MainThreadBetaShape".to_string(),

					Side: "MainThread".to_string(),

					Tile: "Mountain/ExtHostRPC/MainThreadBetaShape".to_string(),

					Match: "exact".to_string(),

					Provider: "Native".to_string(),

					State: "ProductTile".to_string(),
				},
			],

			Methods: vec![MethodRow {
				Surface: "ExtHostRPC/MainThreadBetaShape/$run".to_string(),

				Shape: "MainThreadBetaShape".to_string(),

				Method: "$run".to_string(),

				Side: "MainThread".to_string(),
			}],

			Dispatch: vec![DispatchRow {
				Surface: "ExtHostRPC/MainThreadBetaShape/$run".to_string(),

				Shape: "MainThreadBetaShape".to_string(),

				Method: "$run".to_string(),
			}],

			Gaps: vec![GapRow {
				Surface: "ExtHostRPC/MainThreadGammaShape".to_string(),

				Shape: "MainThreadGammaShape".to_string(),

				Reason: "NoDispatchRows".to_string(),
			}],

			Digests: Digests {
				Handler: "digest-handler".to_string(),

				Method: "digest-method".to_string(),

				Dispatch: "digest-dispatch".to_string(),

				Gap: "digest-gap".to_string(),
			},
		}
	}

	#[test]
	fn Renders_Compact_Vine_Rpc_Handler_Table() {
		let Text = Vine_RPC(&Rows());

		assert!(Text.starts_with("//! # Vine::Generated::RPC"));

		assert!(!Text.contains("Generated by Maintain Codegen Protocol"));

		assert!(Text.contains("const STRINGS: &[&'static str] = &["));

		assert!(Text.contains("const HANDLER_SURFACE: &[u16] = &["));

		assert!(
			Text.contains("const fn Build_Handlers() -> [Handler; 2usize] {")
		);

		assert!(
			Text.contains(
				"pub const HANDLERS: &[Handler] = &Build_Handlers();"
			)
		);

		assert!(Text.contains("pub const DIGEST: &str = \"digest-handler\";"));

		assert!(Text.contains("pub const COUNT: usize = 2usize;"));

		assert!(Text.contains(
			"pub fn Find(Surface: &str) -> Option<&'static Handler> {"
		));

		assert!(Text.contains("pub fn Known(Surface: &str) -> bool {"));

		assert!(Text.contains(".binary_search_by("));

		assert!(!Text.contains("Surface: \"ExtHostRPC/AlphaShape\""));

		assert_eq!(Text.matches("\"ExtHostRPC/AlphaShape\"").count(), 1);

		assert_eq!(
			Decode_Handlers(&Text),
			vec![
				(
					"ExtHostRPC/AlphaShape".to_string(),
					"AlphaShape".to_string(),
					"ExtHost".to_string(),
					"Mountain/ExtHostRPC/AlphaShape".to_string(),
					"exact".to_string(),
					"Passthrough".to_string(),
					"ProductTile".to_string(),
				),
				(
					"ExtHostRPC/MainThreadBetaShape".to_string(),
					"MainThreadBetaShape".to_string(),
					"MainThread".to_string(),
					"Mountain/ExtHostRPC/MainThreadBetaShape".to_string(),
					"exact".to_string(),
					"Native".to_string(),
					"ProductTile".to_string(),
				),
			]
		);
	}

	#[test]
	fn Renders_Compact_Mountain_Rpc_Tables() {
		let Text = Mountain_RPC(&Rows());

		assert!(Text.starts_with("//! # Generated::RPC"));

		assert!(!Text.contains("Generated by Maintain Codegen Protocol"));

		for Marker in [
			"const fn Build_Handlers() -> [Handler; 2usize] {",
			"const fn Build_Methods() -> [Method; 1usize] {",
			"const fn Build_Dispatch() -> [Dispatch; 1usize] {",
			"const fn Build_Gaps() -> [Gap; 1usize] {",
			"pub const HANDLERS: &[Handler] = &Build_Handlers();",
			"pub const METHODS: &[Method] = &Build_Methods();",
			"pub const DISPATCH: &[Dispatch] = &Build_Dispatch();",
			"pub const GAPS: &[Gap] = &Build_Gaps();",
		] {
			assert!(Text.contains(Marker), "missing {Marker}");
		}

		assert!(Text.contains("pub const DIGEST: &str = \"digest-handler\";"));

		assert!(
			Text.contains("pub const METHOD_DIGEST: &str = \"digest-method\";")
		);

		assert!(Text.contains(
			"pub const DISPATCH_DIGEST: &str = \"digest-dispatch\";"
		));

		assert!(Text.contains("pub const GAP_DIGEST: &str = \"digest-gap\";"));

		assert!(!Text.contains("Surface: \"ExtHostRPC/AlphaShape\""));

		assert_eq!(Decode_Handlers(&Text).len(), 2);
	}

	/// Decode the compact handler columns back into row tuples.
	fn Decode_Handlers(
		Text: &str,
	) -> Vec<(String, String, String, String, String, String, String)> {
		let Between = |Start: &str, End: &str| -> String {
			let From = Text.find(Start).expect("start marker") + Start.len();

			let Rest = &Text[From..];

			let To = Rest.find(End).expect("end marker");

			Rest[..To].to_string()
		};

		let Strings: Vec<String> =
			Between("const STRINGS: &[&'static str] = &[", "];")
				.lines()
				.map(str::trim)
				.filter(|Line| !Line.is_empty())
				.map(|Line| {
					serde_json::from_str::<String>(Line.trim_end_matches(','))
						.expect("pool string")
				})
				.collect();

		let Column = |Name: &str| -> Vec<usize> {
			Between(&format!("const {Name}: &[u16] = &["), "];")
				.split(|Character: char| !Character.is_ascii_digit())
				.filter(|Part| !Part.is_empty())
				.map(|Part| Part.parse::<usize>().expect("column index"))
				.collect()
		};

		let Surfaces = Column("HANDLER_SURFACE");

		let Shapes = Column("HANDLER_SHAPE");

		let Sides = Column("HANDLER_SIDE");

		let Tiles = Column("HANDLER_TILE");

		let Matches = Column("HANDLER_MATCH");

		let Providers = Column("HANDLER_PROVIDER");

		let States = Column("HANDLER_STATE");

		Surfaces
			.iter()
			.enumerate()
			.map(|(Index, Surface)| {
				(
					Strings[*Surface].clone(),
					Strings[Shapes[Index]].clone(),
					Strings[Sides[Index]].clone(),
					Strings[Tiles[Index]].clone(),
					Strings[Matches[Index]].clone(),
					Strings[Providers[Index]].clone(),
					Strings[States[Index]].clone(),
				)
			})
			.collect()
	}
}

use proc_macro2::{Ident, Literal, Span, TokenStream};
use quote::quote;

use super::Rows;

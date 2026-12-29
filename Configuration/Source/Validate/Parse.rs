//! # Validate::Parse: real parser-backed extractors shared by the validators
//!
//! ## Contract
//!
//! - TOML goes through the `toml` crate, JSON through `serde_json`, Rust source
//!   through `syn::parse_file`, and TypeScript/JavaScript through the shared
//!   `Syntactic::TypeScript::Parse::File` OXC boundary. No validator
//!   pattern-matches raw source text when a parser can answer the question.
//! - `Extract_Descriptor_Entries`, `Extract_Preset_Rows`, `Extract_Icon_Keys`,
//!   `Extract_Rust_Define_Table`, `Extract_Generate_Handler`,
//!   `Extract_String_Array`, `Extract_Language_Arms` read Rust AST nodes.
//! - `Extract_Define_Table`, `Extract_Import_Meta_Env`, `Extract_Process_Env`,
//!   `Extract_Land_Tiers_Reads`, `Extract_Runtime_Ts_Hits`,
//!   `Extract_Tier_Unions`, `Extract_Tier_Defaults`,
//!   `Extract_Channel_Route_Tier`, `Extract_Resolve_Flags` and
//!   `Extract_Sky_Define_Flags` read OXC AST nodes.
//! - `Strip_Comments` and `Mask_Strings` are lexical helpers that preserve byte
//!   length and line breaks; `Astro_Masked` keeps only Astro frontmatter and
//!   `<script>` bodies in a same-length buffer so OXC can parse them as
//!   TypeScript while offsets still map to original lines.
//! - `MUST` return `Err` when a required source cannot be parsed or a required
//!   declaration is missing (mechanism: `Result` with the file label).
//! - `MUST NOT` use `regex` or hand-rolled text scanning to recover AST data.
//!
//! ## Limits
//!
//! - `Extract_Import_Meta_Env` classifies the direct forms the validators
//!   forbid: dotted, bracketed literal, computed dynamic and bare; a base
//!   wrapped in extra parentheses beyond one level is not unwrapped.
//! - `Extract_Language_Arms` reads string-literal patterns (`"language:x"`)
//!   from match-arm patterns only.
//! - `Extract_Generate_Handler` reads one `generate_handler![...]` macro
//!   invocation; its token walk covers `#[cfg(...)]` attributes, paths and
//!   commas.
//! - `Strip_Comments` and `Mask_Strings` are byte-oriented; UTF-8 sequences are
//!   copied or blanked byte-for-byte, so the output is valid UTF-8 and keeps
//!   the input's byte length.

use std::collections::{BTreeMap, BTreeSet};

use syn::spanned::Spanned as _;
use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		Argument,
		ArrayExpressionElement,
		AssignmentTarget,
		BindingPattern,
		CallExpression,
		ComputedMemberExpression,
		Expression,
		ForOfStatement,
		ImportDeclaration,
		ImportExpression,
		LogicalOperator,
		ObjectExpression,
		ObjectProperty,
		ObjectPropertyKind,
		PropertyKey,
		SpreadElement,
		Statement,
		StaticMemberExpression,
		TSType,
		TSTypeAliasDeclaration,
		TSTypeName,
		TemplateLiteral,
		VariableDeclarator,
	},
	Traverse::{Visit, walk},
};

/// One row of the shared build-time define table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Define_Row {
	/// Define spelling (`__DEV__`, `import.meta.env.Capture`, ...).
	pub Define:String,

	/// Environment variable the define reads.
	pub Env:String,

	/// Default value when the environment variable is absent.
	pub Default:String,

	/// Kind (`Dev`, `Build`, `Env`).
	pub Kind:String,
}

/// One generated profile descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Descriptor {
	/// Generated profile name.
	pub Name:String,

	/// Base pair name.
	pub Base:Option<String>,

	/// Whether this is the `-reactor` variation.
	pub Reactor:Option<bool>,

	/// Cargo profile (`dev`, `release`, ...).
	pub Cargo_Profile:Option<String>,

	/// Route preset name.
	pub Preset:Option<String>,

	/// Shell dimension.
	pub Shell:Option<String>,

	/// Workbench dimension.
	pub Workbench:Option<String>,

	/// Extension-host dimension.
	pub Extension_Host:Option<String>,

	/// Transport dimension.
	pub Transport:Option<String>,

	/// Preset compile set.
	pub Preset_Compile:Option<String>,

	/// Land route id.
	pub LandRoute:Option<String>,

	/// Variant dimension.
	pub Variant:Option<String>,

	/// Pack dimension.
	pub Pack:Option<String>,

	/// Boot flag.
	pub Boot:Option<bool>,

	/// Product dimension.
	pub Product:Option<String>,

	/// Product flavor.
	pub Flavor:Option<String>,

	/// Icon variant key.
	pub Icon:Option<String>,

	/// Route features.
	pub Route_Features:Vec<String>,

	/// DevLog flag.
	pub DevLog:Option<bool>,

	/// Full feature list.
	pub Features:Vec<String>,
}

/// One named route preset row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preset_Row {
	/// Shell dimension.
	pub Shell:String,

	/// Workbench dimension.
	pub Workbench:String,

	/// Extension-host dimension.
	pub Extension_Host:String,

	/// Transport dimension.
	pub Transport:String,

	/// Preset compile set.
	pub Preset_Compile:String,
}

/// One entry of a `generate_handler![...]` command list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Generate_Entry {
	/// Command function name (last path segment).
	pub Name:String,

	/// `feature:<name>` when the entry is `#[cfg(feature = "...")]`-gated, the
	/// raw cfg predicate otherwise, `None` when unconditional.
	pub Cfg:Option<String>,
}

/// The command list and the 1-based line where the handler block starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Generate_Handler {
	/// Commands in declaration order.
	pub Entries:Vec<Generate_Entry>,

	/// 1-based line of the `generate_handler` macro.
	pub Start_Line:usize,
}

/// One generated Cargo alias value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alias {
	/// Profile TOML path.
	pub Config:String,

	/// `build` or `check`.
	pub Verb:String,

	/// Cargo package the alias targets (`Mountain` or `Rest`).
	pub Package:String,

	/// Features after `--features`.
	pub Features:Vec<String>,
}

/// How an `import.meta.env` access was spelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Env_Kind {
	/// `import.meta.env` with no member access.
	Bare,

	/// `import.meta.env.KEY`.
	Dot,

	/// `import.meta.env["KEY"]`.
	Bracket,

	/// `import.meta.env[expr]`.
	Dynamic,
}

/// One `import.meta.env` access in stripped source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Env_Access {
	/// Access shape.
	pub Kind:Env_Kind,

	/// Key for dotted and bracketed-literal accesses.
	pub Key:Option<String>,

	/// Byte offset of `import.meta.env` in the parsed text.
	pub Index:usize,
}

/// One runtime TypeScript parse/transpile pattern hit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Runtime_Ts_Hit {
	/// Pattern id, spelled like the JavaScript validator's ids.
	pub ID:String,

	/// Byte offset in the parsed text.
	pub Index:usize,
}

/// One `Pick<TierXValue>("X", "Default", ...)` row of `Tier.ts`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tier_Pick {
	/// Default value.
	pub Default:String,

	/// Capability key passed as the first argument.
	pub Key:String,

	/// Union name without the `Tier` prefix and `Value` suffix.
	pub Type_Name:String,
}

/// Flags read from `ResolveDefines` in `Defines.ts`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Resolve_Flags {
	/// `Env["__LAND_DEFINES__"]` appears.
	pub Env_Land_Defines:bool,

	/// `DecodeBoundaryJSON(Raw)` appears.
	pub Decode_Boundary_Raw:bool,

	/// `for (const Row of DefineTable)` appears.
	pub Iterates_Table:bool,

	/// `Out[Row.Define] = String(Dev)` appears.
	pub Dev_Bare:bool,

	/// `Out[Row.Define] = JSON.stringify(Increment)` appears.
	pub Increment_JSON:bool,

	/// `Out[Row.Define] = JSON.stringify(Env[Row.Env] ?? Row.Default)`
	/// appears.
	pub Env_JSON:bool,
}

/// Flags read from the `define: { ... }` object of `astro.config.ts`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sky_Define_Flags {
	/// `...ResolveDefines(<build environment>)` spread appears, where the
	/// environment is `process.env` or the shared `ReadEnvironment()` owner.
	pub Spreads_Resolve:bool,

	/// `__LAND_ROUTE__: JSON.stringify(BakedRoute)` appears.
	pub Land_Route:bool,

	/// `__LandTier_Shim__: JSON.stringify(BakedTierShim)` appears.
	pub Land_Tier_Shim:bool,

	/// `Object.entries(BakedRoute.Tiers)` appears.
	pub Tier_Entries:bool,

	/// `` `import.meta.env.Tier${Capability}` `` appears.
	pub Tier_Template:bool,
}

/// Flags read from the whole `astro.config.ts`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sky_Baked_Flags {
	/// `BakedRoute = ResolveRoute(<build environment>)` appears, where the
	/// environment is `process.env` or the shared `ReadEnvironment()` owner.
	pub Baked_Route:bool,

	/// `BakedRoute.Tiers["Shim"] ?? "None"` appears in the shim initialiser.
	pub Tier_Shim_Fallback:bool,
}

// ---------------------------------------------------------------------------
// TOML and JSON helpers
// ---------------------------------------------------------------------------

/// Parse TOML text with the `toml` crate.
pub fn TOML(Text:&str, Source:&str) -> Result<toml::Value, String> {
	toml::from_str::<toml::Value>(Text)
		.map_err(|Error| format!("{Source}: {Error}"))
}

/// Read a dotted path from parsed TOML.
pub fn Get_Path<'a>(
	Value:&'a toml::Value,

	Keys:&[&str],
) -> Option<&'a toml::Value> {
	let mut Target = Value;

	for Key in Keys {
		Target = Target.as_table()?.get(*Key)?;
	}

	Some(Target)
}

/// One string value of an optional TOML entry.
pub fn TOML_Str(Value:Option<&toml::Value>) -> Option<String> {
	Value.and_then(toml::Value::as_str).map(str::to_string)
}

/// The `[features]` table of a parsed Cargo manifest as name → items.
pub fn Feature_Table(Manifest:&toml::Value) -> BTreeMap<String, Vec<String>> {
	let mut Out:BTreeMap<String, Vec<String>> = BTreeMap::new();

	if let Some(Features) =
		Manifest.get("features").and_then(toml::Value::as_table)
	{
		for (Name, Value) in Features {
			Out.insert(
				Name.clone(),
				match Value.as_array() {
					Some(Array) => {
						Array
							.iter()
							.filter_map(toml::Value::as_str)
							.map(str::to_string)
							.collect()
					},

					None => Vec::new(),
				},
			);
		}
	}

	Out
}

/// Split a comma-separated feature string into trimmed non-empty items.
pub fn Split_Csv(Value:&str) -> Vec<String> {
	Value
		.split(',')
		.map(str::trim)
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.collect()
}

/// Parse one generated Cargo alias value, e.g.
/// `--config <path> build -p Mountain|Rest --features A,B`.
pub fn Parse_Alias(Value:&str) -> Option<Alias> {
	let Tokens:Vec<&str> = Value.split_whitespace().collect();

	if Tokens.len() < 5
		|| Tokens[0] != "--config"
		|| Tokens[3] != "-p"
		|| !matches!(Tokens[4], "Mountain" | "Rest")
	{
		return None;
	}

	let Verb = Tokens[2];

	if Verb != "build" && Verb != "check" {
		return None;
	}

	let mut Features:Vec<String> = Vec::new();

	if Tokens.len() == 5 {
		// No `--features` clause.
	} else if Tokens.len() == 7 && Tokens[5] == "--features" {
		let Raw = Tokens[6];

		if Raw.is_empty()
			|| !Raw.bytes().all(|Byte| {
				Byte.is_ascii_alphanumeric() || Byte == b'_' || Byte == b','
			}) {
			return None;
		}

		Features = Raw
			.split(',')
			.filter(|Each| !Each.is_empty())
			.map(str::to_string)
			.collect();
	} else {
		return None;
	}

	Some(Alias {
		Config:Tokens[1].to_string(),
		Verb:Verb.to_string(),
		Package:Tokens[4].to_string(),
		Features,
	})
}

// ---------------------------------------------------------------------------
// Lexical helpers (length-preserving)
// ---------------------------------------------------------------------------

/// Replace `//`, `/* */` and HTML comments with spaces, preserving byte
/// length and newlines so offsets still map to original line numbers.
pub fn Strip_Comments(Text:&str) -> String {
	let Bytes = Text.as_bytes();

	let Length = Bytes.len();

	let mut Chars:Vec<u8> = Bytes.to_vec();

	let mut Index = 0usize;

	// 0 = code, otherwise the active quote byte.
	let mut State:u8 = 0;

	fn Blank(Chars:&mut [u8], From:usize, To:usize) {
		let End = To.min(Chars.len());

		for At in From..End {
			if Chars[At] != b'\n' && Chars[At] != b'\r' {
				Chars[At] = b' ';
			}
		}
	}

	while Index < Length {
		let Char = Bytes[Index];

		let Next = if Index + 1 < Length { Bytes[Index + 1] } else { 0 };

		if State == 0 {
			if Char == b'/' && Next == b'/' {
				let Start = Index;

				while Index < Length && Bytes[Index] != b'\n' {
					Index += 1;
				}

				Blank(&mut Chars, Start, Index);

				continue;
			}

			if Char == b'/' && Next == b'*' {
				let Start = Index;

				Index += 2;

				while Index < Length
					&& !(Bytes[Index] == b'*'
						&& Index + 1 < Length
						&& Bytes[Index + 1] == b'/')
				{
					Index += 1;
				}

				Index = (Index + 2).min(Length);

				Blank(&mut Chars, Start, Index);

				continue;
			}

			if Char == b'<'
				&& Next == b'!'
				&& Index + 3 < Length
				&& Bytes[Index + 2] == b'-'
				&& Bytes[Index + 3] == b'-'
			{
				let Start = Index;

				Index += 4;

				while Index < Length
					&& !(Bytes[Index] == b'-'
						&& Index + 2 < Length
						&& Bytes[Index + 1] == b'-'
						&& Bytes[Index + 2] == b'>')
				{
					Index += 1;
				}

				Index = (Index + 3).min(Length);

				Blank(&mut Chars, Start, Index);

				continue;
			}

			if Char == b'"' || Char == b'\'' || Char == b'`' {
				State = Char;

				Index += 1;

				continue;
			}

			Index += 1;

			continue;
		}

		// Inside a string literal.
		if Char == b'\\' {
			Index += 2;

			continue;
		}

		if Char == State {
			State = 0;

			Index += 1;

			continue;
		}

		if Char == b'\n' && State != b'`' {
			// An unterminated single-line string: recover at end of line.
			State = 0;
		}

		Index += 1;
	}

	String::from_utf8(Chars).unwrap_or_else(|_| Text.to_string())
}

/// Blank the contents of string and template literals (keeping quotes and
/// newlines) so property-name scans cannot match text inside literals.
pub fn Mask_Strings(Text:&str) -> String {
	let Bytes = Text.as_bytes();

	let Length = Bytes.len();

	let mut Chars:Vec<u8> = Bytes.to_vec();

	let mut Index = 0usize;

	while Index < Length {
		let Quote = Bytes[Index];

		if Quote != b'"' && Quote != b'\'' && Quote != b'`' {
			Index += 1;

			continue;
		}

		Index += 1;

		while Index < Length {
			let Char = Bytes[Index];

			if Char == b'\\' {
				Chars[Index] = b' ';

				if Index + 1 < Length && Bytes[Index + 1] != b'\n' {
					Chars[Index + 1] = b' ';
				}

				Index += 2;

				continue;
			}

			if Char == Quote {
				Index += 1;

				break;
			}

			if Char == b'\n' && Quote != b'`' {
				break;
			}

			if Char != b'\n' && Char != b'\r' {
				Chars[Index] = b' ';
			}

			Index += 1;
		}
	}

	String::from_utf8(Chars).unwrap_or_else(|_| Text.to_string())
}

/// Keep only Astro frontmatter and `<script>` bodies in a same-length buffer
/// (everything else becomes spaces; newlines are kept).
pub fn Astro_Masked(Text:&str) -> String {
	let Bytes = Text.as_bytes();

	let Length = Bytes.len();

	let mut Out:Vec<u8> = Bytes
		.iter()
		.map(|Byte| {
			match *Byte {
				b'\n' | b'\r' => *Byte,

				_ => b' ',
			}
		})
		.collect();

	// `<script>` bodies are searched only after the frontmatter: a frontmatter
	// comment or string may mention `<script>` without being a tag.
	let mut Search = 0usize;

	// Frontmatter: the first line is exactly `---` (optionally trailing
	// spaces), ending at the next such line.
	if Bytes.starts_with(b"---") {
		let mut Line_End = 3usize;

		while Line_End < Length && Bytes[Line_End] != b'\n' {
			Line_End += 1;
		}

		let Header_Ok = Bytes[3..Line_End]
			.iter()
			.all(|Byte| *Byte == b' ' || *Byte == b'\r' || *Byte == b'\t');

		if Header_Ok {
			let Body_Start =
				if Line_End < Length { Line_End + 1 } else { Line_End };

			let mut At = Body_Start;

			let mut Body_End = Length;

			while At < Length {
				let mut Eol = At;

				while Eol < Length && Bytes[Eol] != b'\n' {
					Eol += 1;
				}

				let Trimmed:Vec<u8> = Bytes[At..Eol]
					.iter()
					.cloned()
					.filter(|Byte| {
						*Byte != b' ' && *Byte != b'\r' && *Byte != b'\t'
					})
					.collect();

				if Trimmed.as_slice() == b"---" {
					Body_End = At;

					break;
				}

				At = if Eol < Length { Eol + 1 } else { Eol };
			}

			for Index in Body_Start..Body_End {
				Out[Index] = Bytes[Index];
			}

			Search = Body_End;
		}
	}

	// `<script ...> ... </script>` bodies.
	while Search < Length {
		let mut Found:Option<usize> = None;

		let mut Index = Search;

		while Index + 7 <= Length {
			if &Bytes[Index..Index + 7] == b"<script".as_slice() {
				Found = Some(Index);

				break;
			}

			Index += 1;
		}

		let Some(Start) = Found else {
			break;
		};

		let mut Open_End = Start + 7;

		while Open_End < Length && Bytes[Open_End] != b'>' {
			Open_End += 1;
		}

		if Open_End >= Length {
			break;
		}

		// A self-closing `<script ... />` tag has no body: skip it instead of
		// copying the surrounding markup as if it were script source.
		let mut Before_Close = Open_End;

		while Before_Close > Start
			&& matches!(Bytes[Before_Close - 1], b' ' | b'\t' | b'\r' | b'\n')
		{
			Before_Close -= 1;
		}

		if Before_Close > Start && Bytes[Before_Close - 1] == b'/' {
			Search = Open_End + 1;

			continue;
		}

		let Body_Start = Open_End + 1;

		let mut End = Body_Start;

		let mut Body_End = Length;

		while End + 9 <= Length {
			if &Bytes[End..End + 9] == b"</script>".as_slice() {
				Body_End = End;

				break;
			}

			End += 1;
		}

		for Index in Body_Start..Body_End {
			Out[Index] = Bytes[Index];
		}

		Search = if Body_End < Length { Body_End + 9 } else { Length };
	}

	String::from_utf8_lossy(&Out).into_owned()
}

// ---------------------------------------------------------------------------
// Rust (syn) extractors
// ---------------------------------------------------------------------------

fn Str_Lit(Expr:&syn::Expr) -> Option<String> {
	match Expr {
		syn::Expr::Lit(Literal) => {
			match &Literal.lit {
				syn::Lit::Str(Text) => Some(Text.value()),

				_ => None,
			}
		},

		_ => None,
	}
}

fn Bool_Lit(Expr:&syn::Expr) -> Option<bool> {
	match Expr {
		syn::Expr::Lit(Literal) => {
			match &Literal.lit {
				syn::Lit::Bool(Value) => Some(Value.value),

				_ => None,
			}
		},

		_ => None,
	}
}

fn Unwrap_Reference<'a>(Expr:&'a syn::Expr) -> &'a syn::Expr {
	match Expr {
		syn::Expr::Reference(Value) => Unwrap_Reference(&Value.expr),

		_ => Expr,
	}
}

fn Str_Array(Expr:&syn::Expr) -> Option<Vec<String>> {
	let Array = match Unwrap_Reference(Expr) {
		syn::Expr::Array(Value) => Value,

		_ => return None,
	};

	let mut Out:Vec<String> = Vec::new();

	for Each in &Array.elems {
		Out.push(Str_Lit(Each)?);
	}

	Some(Out)
}

/// Parse the generated `Profile_Descriptors.rs` table into descriptor rows.
pub fn Extract_Descriptor_Entries(
	Source:&str,
) -> Result<Vec<Descriptor>, String> {
	let File = syn::parse_file(Source)
		.map_err(|Error| format!("Profile_Descriptors.rs: {Error}"))?;

	let mut Entries:Vec<Descriptor> = Vec::new();

	for Item in &File.items {
		let syn::Item::Const(Value) = Item else {
			continue;
		};

		if Value.ident != "Const" {
			continue;
		}

		let syn::Expr::Array(Array) = Unwrap_Reference(&Value.expr) else {
			continue;
		};

		for Each in &Array.elems {
			let syn::Expr::Struct(Structure) = Each else {
				continue;
			};

			if !Structure
				.path
				.segments
				.last()
				.is_some_and(|Segment| Segment.ident == "Descriptor")
			{
				continue;
			}

			let mut Name:Option<String> = None;

			let mut Base:Option<String> = None;

			let mut Reactor:Option<bool> = None;

			let mut Cargo_Profile:Option<String> = None;

			let mut Preset:Option<String> = None;

			let mut Shell:Option<String> = None;

			let mut Workbench:Option<String> = None;

			let mut Extension_Host:Option<String> = None;

			let mut Transport:Option<String> = None;

			let mut Preset_Compile:Option<String> = None;

			let mut LandRoute:Option<String> = None;

			let mut Variant:Option<String> = None;

			let mut Pack:Option<String> = None;

			let mut Boot:Option<bool> = None;

			let mut Product:Option<String> = None;

			let mut Flavor:Option<String> = None;

			let mut Icon:Option<String> = None;

			let mut Route_Features:Vec<String> = Vec::new();

			let mut DevLog:Option<bool> = None;

			let mut Features:Vec<String> = Vec::new();

			for Field in &Structure.fields {
				let syn::Member::Named(Key) = &Field.member else {
					continue;
				};

				match Key.to_string().as_str() {
					"Name" => Name = Str_Lit(&Field.expr),

					"Base" => Base = Str_Lit(&Field.expr),

					"Reactor" => Reactor = Bool_Lit(&Field.expr),

					"Cargo_Profile" => Cargo_Profile = Str_Lit(&Field.expr),

					"Preset" => Preset = Str_Lit(&Field.expr),

					"Shell" => Shell = Str_Lit(&Field.expr),

					"Workbench" => Workbench = Str_Lit(&Field.expr),

					"ExtensionHost" => Extension_Host = Str_Lit(&Field.expr),

					"Transport" => Transport = Str_Lit(&Field.expr),

					"Preset_Compile" => Preset_Compile = Str_Lit(&Field.expr),

					"LandRoute" => LandRoute = Str_Lit(&Field.expr),

					"Variant" => Variant = Str_Lit(&Field.expr),

					"Pack" => Pack = Str_Lit(&Field.expr),

					"Boot" => Boot = Bool_Lit(&Field.expr),

					"Product" => Product = Str_Lit(&Field.expr),

					"Flavor" => Flavor = Str_Lit(&Field.expr),

					"Icon" => Icon = Str_Lit(&Field.expr),

					"Route_Features" => {
						Route_Features =
							Str_Array(&Field.expr).unwrap_or_default()
					},

					"DevLog" => DevLog = Bool_Lit(&Field.expr),

					"Features" => {
						Features = Str_Array(&Field.expr).unwrap_or_default()
					},

					_ => {},
				}
			}

			if let Some(Name) = Name {
				Entries.push(Descriptor {
					Name,
					Base,
					Reactor,
					Cargo_Profile,
					Preset,
					Shell,
					Workbench,
					Extension_Host,
					Transport,
					Preset_Compile,
					LandRoute,
					Variant,
					Pack,
					Boot,
					Product,
					Flavor,
					Icon,
					Route_Features,
					DevLog,
					Features,
				});
			}
		}
	}

	Ok(Entries)
}

/// Parse the named route presets from `Presets.rs` into name → row.
pub fn Extract_Preset_Rows(
	Source:&str,
) -> Result<BTreeMap<String, Preset_Row>, String> {
	let File = syn::parse_file(Source)
		.map_err(|Error| format!("Presets.rs: {Error}"))?;

	let mut Rows:BTreeMap<String, Preset_Row> = BTreeMap::new();

	for Item in &File.items {
		let syn::Item::Const(Value) = Item else {
			continue;
		};

		if Value.ident != "Const" {
			continue;
		}

		let syn::Expr::Array(Array) = Unwrap_Reference(&Value.expr) else {
			continue;
		};

		for Each in &Array.elems {
			let syn::Expr::Tuple(Tuple) = Each else {
				continue;
			};

			let mut Texts:Vec<String> = Vec::new();

			for Field in &Tuple.elems {
				let Some(Text) = Str_Lit(Field) else {
					Texts.clear();

					break;
				};

				Texts.push(Text);
			}

			if let [
				Name,
				Shell,
				Workbench,
				Extension_Host,
				Transport,
				Preset_Compile,
			] = Texts.as_slice()
			{
				Rows.insert(
					Name.clone(),
					Preset_Row {
						Shell:Shell.clone(),
						Workbench:Workbench.clone(),
						Extension_Host:Extension_Host.clone(),
						Transport:Transport.clone(),
						Preset_Compile:Preset_Compile.clone(),
					},
				);
			}
		}
	}

	Ok(Rows)
}

struct Icon_Keys_Visitor {
	Keys:BTreeSet<String>,
}

impl<'ast> syn::visit::Visit<'ast> for Icon_Keys_Visitor {
	fn visit_expr_method_call(&mut self, Node:&'ast syn::ExprMethodCall) {
		if Node.method == "eq_ignore_ascii_case" {
			if let Some(syn::Expr::Lit(Literal)) = Node.args.first() {
				if let syn::Lit::Str(Text) = &Literal.lit {
					self.Keys.insert(Text.value().to_ascii_lowercase());
				}
			}
		}

		syn::visit::visit_expr_method_call(self, Node);
	}
}

/// Parse the stable icon variant keys from Maintain's `Icon/Variant.rs`.
pub fn Extract_Icon_Keys(Source:&str) -> Result<BTreeSet<String>, String> {
	let File = syn::parse_file(Source)
		.map_err(|Error| format!("Icon/Variant.rs: {Error}"))?;

	let mut Visitor = Icon_Keys_Visitor { Keys:BTreeSet::new() };

	for Item in &File.items {
		match Item {
			syn::Item::Impl(Implementation) => {
				for Each in &Implementation.items {
					if let syn::ImplItem::Fn(Function) = Each {
						if Function.sig.ident == "From_Key" {
							syn::visit::Visit::visit_block(
								&mut Visitor,
								&Function.block,
							);
						}
					}
				}
			},

			syn::Item::Fn(Function) => {
				if Function.sig.ident == "From_Key" {
					syn::visit::Visit::visit_block(
						&mut Visitor,
						&Function.block,
					);
				}
			},

			_ => {},
		}
	}

	Ok(Visitor.Keys)
}

/// Read `Build::Define::Table` rows from Common's `Table.rs` through the
/// existing `Derive::Define::Extract` syn extractor.
pub fn Extract_Rust_Define_Table(
	Source:&str,

	Path:&str,
) -> Result<Vec<Define_Row>, String> {
	let Rows = ::Derive::Define::Extract::Fn::Fn(Source, Path)
		.map_err(|Each| Each.join("; "))?;

	Ok(Rows
		.into_iter()
		.map(|Each| {
			Define_Row {
				Define:Each.Define,
				Env:Each.Env,
				Default:Each.Default,
				Kind:Each.Kind,
			}
		})
		.collect())
}

fn Cfg_Text(Tokens:proc_macro2::TokenStream) -> (Option<String>, String) {
	let mut Feature:Option<String> = None;

	let mut Saw_Feature = false;

	let mut Inner_Text = String::new();

	for Token in Tokens {
		match &Token {
			proc_macro2::TokenTree::Group(Group) => {
				if Group.delimiter() == proc_macro2::Delimiter::Parenthesis {
					Inner_Text = Group.stream().to_string();
				}

				for Nested in Group.stream() {
					if let proc_macro2::TokenTree::Ident(Ident) = &Nested {
						if Ident.to_string() == "feature" {
							Saw_Feature = true;
						}
					}

					if Saw_Feature {
						if let proc_macro2::TokenTree::Literal(Literal) =
							&Nested
						{
							let Text = Literal.to_string();

							if Text.starts_with('"')
								&& Text.ends_with('"')
								&& Text.len() >= 2
							{
								Feature =
									Some(Text[1..Text.len() - 1].to_string());

								Saw_Feature = false;
							}
						}
					}
				}
			},

			_ => {},
		}
	}

	(Feature, Inner_Text.trim().to_string())
}

fn Parse_Handler_Tokens(
	Tokens:proc_macro2::TokenStream,
) -> Vec<Generate_Entry> {
	let List:Vec<proc_macro2::TokenTree> = Tokens.into_iter().collect();

	let mut Entries:Vec<Generate_Entry> = Vec::new();

	let mut Pending_Cfg:Option<String> = None;

	let mut Path_Segments:Vec<String> = Vec::new();

	let mut Index = 0usize;

	let Flush = |Path_Segments:&mut Vec<String>,

	             Pending_Cfg:&mut Option<String>,

	             Entries:&mut Vec<Generate_Entry>| {
		if let Some(Last) = Path_Segments.pop() {
			Entries.push(Generate_Entry { Name:Last, Cfg:Pending_Cfg.take() });
		}

		Path_Segments.clear();
	};

	while Index < List.len() {
		match &List[Index] {
			proc_macro2::TokenTree::Punct(Punct) => {
				match Punct.as_char() {
					',' => {
						Flush(
							&mut Path_Segments,
							&mut Pending_Cfg,
							&mut Entries,
						);

						Index += 1;
					},

					':' => {
						Index += 1;
					},

					'#' => {
						if let Some(proc_macro2::TokenTree::Group(Group)) =
							List.get(Index + 1)
						{
							if Group.delimiter()
								== proc_macro2::Delimiter::Bracket
							{
								let (Feature, Raw) = Cfg_Text(Group.stream());

								Pending_Cfg = Some(match Feature {
									Some(Name) => format!("feature:{Name}"),

									None => Raw,
								});
							}
						}

						Index += 2;
					},

					_ => {
						Index += 1;
					},
				}
			},

			proc_macro2::TokenTree::Ident(Ident) => {
				Path_Segments.push(Ident.to_string());

				Index += 1;
			},

			_ => {
				Index += 1;
			},
		}
	}

	Flush(&mut Path_Segments, &mut Pending_Cfg, &mut Entries);

	Entries
}

struct Handler_Visitor {
	Entries:Vec<Generate_Entry>,

	Found:bool,
}

impl<'ast> syn::visit::Visit<'ast> for Handler_Visitor {
	fn visit_macro(&mut self, Node:&'ast syn::Macro) {
		if self.Found {
			return;
		}

		if Node
			.path
			.segments
			.last()
			.is_some_and(|Segment| Segment.ident == "generate_handler")
		{
			self.Found = true;

			self.Entries = Parse_Handler_Tokens(Node.tokens.clone());
		}
	}
}

/// Extract the command list from Mountain's
/// `invoke_handler(generate_handler![…])`.
pub fn Extract_Generate_Handler(
	Source:&str,
) -> Result<Option<Generate_Handler>, String> {
	let File = syn::parse_file(Source)
		.map_err(|Error| format!("generate_handler source: {Error}"))?;

	let mut Visitor = Handler_Visitor { Entries:Vec::new(), Found:false };

	syn::visit::Visit::visit_file(&mut Visitor, &File);

	match Visitor.Found {
		true => {
			Ok(Some(Generate_Handler {
				Entries:Visitor.Entries,
				Start_Line:Source
					.find("generate_handler")
					.map(|Index| {
						crate::Validate::Repository::Line_At(Source, Index)
					})
					.unwrap_or(1),
			}))
		},

		false => Ok(None),
	}
}

fn Find_Mod_Const_Strings(
	Items:&[syn::Item],

	Const_Name:&str,
) -> Option<Vec<String>> {
	for Item in Items {
		if let syn::Item::Const(Value) = Item {
			if Value.ident == Const_Name {
				if let Some(Texts) = Str_Array(&Value.expr) {
					return Some(Texts);
				}
			}
		}
	}

	None
}

fn Find_Module_Const_Strings(
	Items:&[syn::Item],

	Module_Name:&str,

	Const_Name:&str,
) -> Option<Vec<String>> {
	for Item in Items {
		if let syn::Item::Mod(Module) = Item {
			if Module.ident == Module_Name {
				if let Some((_, Inner)) = &Module.content {
					return Find_Mod_Const_Strings(Inner, Const_Name);
				}
			}
		}
	}

	None
}

/// Parse one `pub mod Name { pub const Const:&[&str] = &[ … ]; }` table.
pub fn Extract_String_Array(
	Source:&str,

	Module_Name:&str,
) -> Result<Option<Vec<String>>, String> {
	let File = syn::parse_file(Source)
		.map_err(|Error| format!("{Module_Name}: {Error}"))?;

	Ok(Find_Module_Const_Strings(&File.items, Module_Name, "Const"))
}

/// Find a named constant array of strings anywhere in a Rust file.
pub fn Extract_Named_Const_Strings(
	Source:&str,

	Const_Name:&str,
) -> Result<Option<Vec<String>>, String> {
	let File = syn::parse_file(Source)
		.map_err(|Error| format!("{Const_Name}: {Error}"))?;

	if let Some(Texts) = Find_Mod_Const_Strings(&File.items, Const_Name) {
		return Ok(Some(Texts));
	}

	Ok(Find_Const_Strings_Recursive(&File.items, Const_Name))
}

fn Find_Const_Strings_Recursive(
	Items:&[syn::Item],

	Const_Name:&str,
) -> Option<Vec<String>> {
	for Item in Items {
		match Item {
			syn::Item::Mod(Module) => {
				if let Some((_, Inner)) = &Module.content {
					if let Some(Texts) =
						Find_Const_Strings_Recursive(Inner, Const_Name)
					{
						return Some(Texts);
					}
				}
			},

			syn::Item::Const(Value) => {
				if Value.ident == Const_Name {
					if let Some(Texts) = Str_Array(&Value.expr) {
						return Some(Texts);
					}
				}
			},

			_ => {},
		}
	}

	None
}

fn Count_String_Literals(Expr:&syn::Expr) -> usize {
	match Expr {
		syn::Expr::Lit(Literal) => {
			match &Literal.lit {
				syn::Lit::Str(_) => 1,

				_ => 0,
			}
		},

		syn::Expr::Array(Value) => {
			Value.elems.iter().map(Count_String_Literals).sum()
		},

		syn::Expr::Tuple(Value) => {
			Value.elems.iter().map(Count_String_Literals).sum()
		},

		syn::Expr::Reference(Value) => Count_String_Literals(&Value.expr),

		syn::Expr::Paren(Value) => Count_String_Literals(&Value.expr),

		syn::Expr::Group(Value) => Count_String_Literals(&Value.expr),

		_ => 0,
	}
}

fn Find_Const_Literal_Count(Items:&[syn::Item]) -> Option<usize> {
	for Item in Items {
		match Item {
			syn::Item::Mod(Module) => {
				if let Some((_, Inner)) = &Module.content {
					if let Some(Count) = Find_Const_Literal_Count(Inner) {
						return Some(Count);
					}
				}
			},

			syn::Item::Const(Value) => {
				if Value.ident == "Const" {
					if let Some(Array) = Str_Array_Expr(&Value.expr) {
						return Some(
							Array
								.iter()
								.map(|Each| Count_String_Literals(Each))
								.sum(),
						);
					}
				}
			},

			_ => {},
		}
	}

	None
}

fn Str_Array_Expr(Expr:&syn::Expr) -> Option<Vec<&syn::Expr>> {
	let Array = match Unwrap_Reference(Expr) {
		syn::Expr::Array(Value) => Value,

		_ => return None,
	};

	Some(Array.elems.iter().collect())
}

/// Count the string literals of the first `const Const:&[&str] = &[ … ];`
/// array in a consumer file.
pub fn Extract_Const_Literal_Count(Source:&str) -> Result<usize, String> {
	let File = syn::parse_file(Source)
		.map_err(|Error| format!("consumer: {Error}"))?;

	Ok(Find_Const_Literal_Count(&File.items).unwrap_or(0))
}

struct Language_Arms_Visitor {
	Arms:Vec<String>,

	Seen:BTreeSet<String>,
}

impl<'ast> syn::visit::Visit<'ast> for Language_Arms_Visitor {
	fn visit_pat(&mut self, Node:&'ast syn::Pat) {
		match Node {
			syn::Pat::Lit(Literal) => {
				if let syn::Lit::Str(Text) = &Literal.lit {
					if let Some(Rest) = Text.value().strip_prefix("language:") {
						if self.Seen.insert(Rest.to_string()) {
							self.Arms.push(Rest.to_string());
						}
					}
				}
			},

			syn::Pat::Or(Or) => {
				for Case in &Or.cases {
					self.visit_pat(Case);
				}
			},

			syn::Pat::Paren(Paren) => {
				self.visit_pat(&Paren.pat);
			},

			_ => {},
		}
	}
}

/// Extract the `"language:*"` match-arm values of `Route.rs` in
/// first-appearance order.
pub fn Extract_Language_Arms(Source:&str) -> Result<Vec<String>, String> {
	let File = syn::parse_file(Source)
		.map_err(|Error| format!("Route.rs: {Error}"))?;

	let mut Visitor =
		Language_Arms_Visitor { Arms:Vec::new(), Seen:BTreeSet::new() };

	syn::visit::Visit::visit_file(&mut Visitor, &File);

	Ok(Visitor.Arms)
}

// ---------------------------------------------------------------------------
// TypeScript (OXC) extractors
// ---------------------------------------------------------------------------

fn Is_Ident(Expr:&Expression<'_>, Name:&str) -> bool {
	matches!(Expr, Expression::Identifier(Ident) if Ident.name.as_str() == Name)
}

fn Is_Member(Expr:&Expression<'_>, Object:&str, Property:&str) -> bool {
	match Expr {
		Expression::StaticMemberExpression(Member) => {
			Is_Ident(&Member.object, Object)
				&& Member.property.name.as_str() == Property
		},

		_ => false,
	}
}

fn Is_JSON_Stringify(Expr:&Expression<'_>, Name:&str) -> bool {
	match Expr {
		Expression::CallExpression(Call) => {
			Is_Member(&Call.callee, "JSON", "stringify")
				&& matches!(Call.arguments.first(), Some(Argument::Identifier(Ident)) if Ident.name.as_str() == Name)
		},

		_ => false,
	}
}

fn Is_Process_Env(Expr:&Expression<'_>) -> bool {
	match Expr {
		Expression::StaticMemberExpression(Member) => {
			Member.property.name.as_str() == "env"
				&& Ends_With_Process(&Member.object)
		},

		Expression::ParenthesizedExpression(Paren) => {
			Is_Process_Env(&Paren.expression)
		},

		_ => false,
	}
}

fn Argument_Is_Process_Env(Arg:&Argument<'_>) -> bool {
	match Arg {
		Argument::StaticMemberExpression(Member) => {
			Member.property.name.as_str() == "env"
				&& Ends_With_Process(&Member.object)
		},

		Argument::ParenthesizedExpression(Paren) => {
			Is_Process_Env(&Paren.expression)
		},

		_ => false,
	}
}

/// Whether `Arg` is the build environment: the raw `process.env` expression
/// or the shared generated `ReadEnvironment()` owner (Common's
/// `EnvironmentRegistry` projection), which is the sanctioned build-time
/// environment reader.
fn Argument_Is_Environment_Owner(Arg:&Argument<'_>) -> bool {
	if Argument_Is_Process_Env(Arg) {
		return true;
	}

	match Arg {
		Argument::CallExpression(Call) => {
			Is_Ident(&Call.callee, "ReadEnvironment")
				&& Call.arguments.is_empty()
		},

		Argument::ParenthesizedExpression(Paren) => {
			Is_Environment_Owner(&Paren.expression)
		},

		_ => false,
	}
}

/// Whether `Expr` is a call to the shared `ReadEnvironment()` owner.
fn Is_Environment_Owner(Expr:&Expression<'_>) -> bool {
	match Expr {
		Expression::CallExpression(Call) => {
			Is_Ident(&Call.callee, "ReadEnvironment")
				&& Call.arguments.is_empty()
		},

		Expression::ParenthesizedExpression(Paren) => {
			Is_Environment_Owner(&Paren.expression)
		},

		_ => false,
	}
}

fn Ends_With_Process(Expr:&Expression<'_>) -> bool {
	match Expr {
		Expression::Identifier(Ident) => Ident.name.as_str() == "process",

		Expression::StaticMemberExpression(Member) => {
			Member.property.name.as_str() == "process"
		},

		Expression::ComputedMemberExpression(Member) => {
			matches!(&Member.expression, Expression::StringLiteral(Text) if Text.value.as_str() == Some("process"))
		},

		Expression::ParenthesizedExpression(Paren) => {
			Ends_With_Process(&Paren.expression)
		},

		_ => false,
	}
}

struct Define_Table_Visitor {
	Rows:Vec<Define_Row>,

	Found:bool,
}

impl<'a> Visit<'a> for Define_Table_Visitor {
	fn visit_variable_declarator(&mut self, It:&VariableDeclarator<'a>) {
		if let BindingPattern::BindingIdentifier(Ident) = &It.id {
			if Ident.name.as_str() == "DefineTable" {
				if let Some(Expression::ArrayExpression(Array)) = &It.init {
					self.Found = true;

					for Element in &Array.elements {
						let Object = match Element {
							ArrayExpressionElement::ObjectExpression(
								Object,
							) => Object,

							_ => continue,
						};

						let mut Define:Option<String> = None;

						let mut Env:Option<String> = None;

						let mut Default:Option<String> = None;

						let mut Kind:Option<String> = None;

						for Property in &Object.properties {
							let ObjectPropertyKind::ObjectProperty(Property) =
								Property
							else {
								continue;
							};

							let Key = match &Property.key {
								PropertyKey::StaticIdentifier(Key) => {
									Key.name.as_str()
								},

								PropertyKey::StaticStringLiteral(Key) => {
									Key.value.as_str().unwrap_or("")
								},

								_ => continue,
							};

							let Value = match &Property.value {
								Expression::StringLiteral(Value) => {
									Value.value.as_str().map(str::to_string)
								},

								_ => None,
							};

							match Key {
								"Define" => Define = Value,

								"Env" => Env = Value,

								"Default" => Default = Value,

								"Kind" => Kind = Value,

								_ => {},
							}
						}

						if let (
							Some(Define),
							Some(Env),
							Some(Default),
							Some(Kind),
						) = (Define, Env, Default, Kind)
						{
							self.Rows.push(Define_Row {
								Define,
								Env,
								Default,
								Kind,
							});
						}
					}
				}
			}
		}

		walk::walk_variable_declarator(self, It);
	}
}

/// Parse the `DefineTable` entries out of Wind's generated `Defines.ts`.
pub fn Extract_Define_Table(Source:&str) -> Result<Vec<Define_Row>, String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		Source,
		"Defines.ts",
	);

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"Defines.ts: {}",
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).join("; ")
		));
	}

	let mut Visitor = Define_Table_Visitor { Rows:Vec::new(), Found:false };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Visitor);

	match Visitor.Found {
		true => Ok(Visitor.Rows),

		false => Err(String::from("Defines.ts: DefineTable array not found")),
	}
}

struct Env_Visitor {
	Bases:Vec<usize>,

	Dots:Vec<(usize, String)>,

	Brackets:Vec<(usize, Option<String>)>,
}

impl<'a> Visit<'a> for Env_Visitor {
	fn visit_static_member_expression(
		&mut self,

		It:&StaticMemberExpression<'a>,
	) {
		if It.property.name.as_str() == "env"
			&& matches!(&It.object, Expression::ImportMeta(_))
		{
			self.Bases.push(It.span.start as usize);
		}

		if let Some(Start) = Env_Base_Start(&It.object) {
			self.Dots.push((Start, It.property.name.to_string()));
		}

		walk::walk_static_member_expression(self, It);
	}

	fn visit_computed_member_expression(
		&mut self,

		It:&ComputedMemberExpression<'a>,
	) {
		if let Some(Start) = Env_Base_Start(&It.object) {
			self.Brackets.push((
				Start,
				match &It.expression {
					Expression::StringLiteral(Text) => {
						Text.value.as_str().map(str::to_string)
					},

					_ => None,
				},
			));
		}

		walk::walk_computed_member_expression(self, It);
	}
}

fn Env_Base_Start(Expr:&Expression<'_>) -> Option<usize> {
	match Expr {
		Expression::ParenthesizedExpression(Paren) => {
			Env_Base_Start(&Paren.expression)
		},

		Expression::StaticMemberExpression(Member) => {
			if Member.property.name.as_str() == "env"
				&& matches!(&Member.object, Expression::ImportMeta(_))
			{
				Some(Member.span.start as usize)
			} else {
				None
			}
		},

		_ => None,
	}
}

/// Find every `import.meta.env` access in parsed TypeScript/JavaScript.
pub fn Extract_Import_Meta_Env(
	Source:&str,

	File_Path:&str,
) -> Result<Vec<Env_Access>, String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::File::Fn(&Allocator, Source, File_Path);

	if !Parsed.diagnostics.is_empty() {
		let Messages = Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed);

		return Err(format!("{File_Path}: {}", Messages.join("; ")));
	}

	let mut Visitor =
		Env_Visitor { Bases:Vec::new(), Dots:Vec::new(), Brackets:Vec::new() };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Visitor);

	let mut Accesses:Vec<Env_Access> = Vec::new();

	for Start in Visitor.Bases {
		if let Some((_, Key)) =
			Visitor.Dots.iter().find(|(Each, _)| *Each == Start)
		{
			Accesses.push(Env_Access {
				Kind:Env_Kind::Dot,
				Key:Some(Key.clone()),
				Index:Start,
			});

			continue;
		}

		if let Some((_, Key)) =
			Visitor.Brackets.iter().find(|(Each, _)| *Each == Start)
		{
			match Key {
				Some(Key) => {
					Accesses.push(Env_Access {
						Kind:Env_Kind::Bracket,
						Key:Some(Key.clone()),
						Index:Start,
					})
				},

				None => {
					Accesses.push(Env_Access {
						Kind:Env_Kind::Dynamic,
						Key:None,
						Index:Start,
					})
				},
			}

			continue;
		}

		Accesses.push(Env_Access {
			Kind:Env_Kind::Bare,
			Key:None,
			Index:Start,
		});
	}

	Accesses.sort_by_key(|Each| Each.Index);

	Ok(Accesses)
}

struct Process_Env_Visitor {
	Offsets:Vec<usize>,
}

impl<'a> Visit<'a> for Process_Env_Visitor {
	fn visit_static_member_expression(
		&mut self,

		It:&StaticMemberExpression<'a>,
	) {
		if It.property.name.as_str() == "env" && Ends_With_Process(&It.object) {
			self.Offsets.push(It.span.start as usize);
		}

		walk::walk_static_member_expression(self, It);
	}
}

/// Find every `process.env` access in parsed TypeScript/JavaScript.
pub fn Extract_Process_Env(
	Source:&str,

	File_Path:&str,
) -> Result<Vec<usize>, String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::File::Fn(&Allocator, Source, File_Path);

	if !Parsed.diagnostics.is_empty() {
		let Messages = Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed);

		return Err(format!("{File_Path}: {}", Messages.join("; ")));
	}

	let mut Visitor = Process_Env_Visitor { Offsets:Vec::new() };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Visitor);

	Ok(Visitor.Offsets)
}

struct Land_Tiers_Visitor {
	Offsets:Vec<usize>,
}

impl<'a> Visit<'a> for Land_Tiers_Visitor {
	fn visit_static_member_expression(
		&mut self,

		It:&StaticMemberExpression<'a>,
	) {
		if It.property.name.as_str() == "__LandTiers" {
			self.Offsets.push(It.span.start as usize);
		}

		walk::walk_static_member_expression(self, It);
	}
}

/// Find every dotted `__LandTiers` member read in parsed TypeScript/JavaScript.
pub fn Extract_Land_Tiers_Reads(
	Source:&str,

	File_Path:&str,
) -> Result<Vec<usize>, String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::File::Fn(&Allocator, Source, File_Path);

	if !Parsed.diagnostics.is_empty() {
		let Messages = Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed);

		return Err(format!("{File_Path}: {}", Messages.join("; ")));
	}

	let mut Visitor = Land_Tiers_Visitor { Offsets:Vec::new() };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Visitor);

	Ok(Visitor.Offsets)
}

struct Runtime_Ts_Visitor {
	Hits:Vec<Runtime_Ts_Hit>,
}

impl<'a> Visit<'a> for Runtime_Ts_Visitor {
	fn visit_import_declaration(&mut self, It:&ImportDeclaration<'a>) {
		let ID = match It.source.value.as_str().unwrap_or("") {
			"typescript" => Some("typescript import"),

			"@babel/parser" => Some("@babel/parser import"),

			"@swc/core" => Some("@swc/core import"),

			_ => None,
		};

		if let Some(ID) = ID {
			self.Hits.push(Runtime_Ts_Hit {
				ID:ID.to_string(),
				Index:It.span.start as usize,
			});
		}

		walk::walk_import_declaration(self, It);
	}

	fn visit_import_expression(&mut self, It:&ImportExpression<'a>) {
		if let Expression::StringLiteral(Text) = &It.source {
			if Text.value.as_str() == Some("typescript") {
				self.Hits.push(Runtime_Ts_Hit {
					ID:String::from("typescript dynamic import"),
					Index:It.span.start as usize,
				});
			}
		}

		walk::walk_import_expression(self, It);
	}

	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		let First_String = match It.arguments.first() {
			Some(Argument::StringLiteral(Text)) => {
				Text.value.as_str().map(str::to_string)
			},

			_ => None,
		};

		let ID:Option<&str> = match &It.callee {
			Expression::Identifier(Ident) => {
				match Ident.name.as_str() {
					"require"
						if First_String.as_deref() == Some("typescript") =>
					{
						Some("typescript require")
					},

					"transpileModule" => Some("transpileModule"),

					"createLanguageService" => Some("createLanguageService"),

					_ => None,
				}
			},

			Expression::StaticMemberExpression(Member) => {
				match (&Member.object, Member.property.name.as_str()) {
					(
						Expression::Identifier(Object),
						"transpile" | "transpileModule",
					) if Object.name.as_str() == "ts" => Some("ts.transpile"),

					(Expression::Identifier(Object), "createSourceFile")
						if Object.name.as_str() == "ts" =>
					{
						Some("ts.createSourceFile")
					},

					(Expression::Identifier(Object), "createProgram")
						if Object.name.as_str() == "ts" =>
					{
						Some("ts.createProgram")
					},

					(
						Expression::Identifier(Object),
						"transform" | "transformSync",
					) if Object.name.as_str() == "esbuild" => Some("esbuild.transform"),

					_ => None,
				}
			},

			_ => None,
		};

		if let Some(ID) = ID {
			self.Hits.push(Runtime_Ts_Hit {
				ID:ID.to_string(),
				Index:It.span.start as usize,
			});
		}

		walk::walk_call_expression(self, It);
	}
}

/// Find runtime TypeScript parse/transpile API usage in parsed source.
pub fn Extract_Runtime_Ts_Hits(
	Source:&str,

	File_Path:&str,
) -> Result<Vec<Runtime_Ts_Hit>, String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::File::Fn(&Allocator, Source, File_Path);

	if !Parsed.diagnostics.is_empty() {
		let Messages = Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed);

		return Err(format!("{File_Path}: {}", Messages.join("; ")));
	}

	let mut Visitor = Runtime_Ts_Visitor { Hits:Vec::new() };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Visitor);

	Ok(Visitor.Hits)
}

struct Tier_Unions_Visitor {
	Unions:BTreeMap<String, BTreeSet<String>>,
}

impl<'a> Visit<'a> for Tier_Unions_Visitor {
	fn visit_ts_type_alias_declaration(
		&mut self,

		It:&TSTypeAliasDeclaration<'a>,
	) {
		if let Some(Middle) = It
			.id
			.name
			.as_str()
			.strip_prefix("Tier")
			.and_then(|Rest| Rest.strip_suffix("Value"))
		{
			if !Middle.is_empty() {
				let mut Values:BTreeSet<String> = BTreeSet::new();

				if let TSType::TSUnionType(Union) = &It.type_annotation {
					for Member in &Union.types {
						if let TSType::TSLiteralType(Literal) = Member {
							if let Syntactic::TypeScript::Oxc::Ast::ast::TSLiteral::StringLiteral(
								Text,
							) = &Literal.literal
							{
								Values.insert(
									Text.value
										.as_str()
										.unwrap_or("")
										.to_string(),
								);
							}
						}
					}
				}

				if !Values.is_empty() {
					self.Unions.insert(Middle.to_string(), Values);
				}
			}
		}

		walk::walk_ts_type_alias_declaration(self, It);
	}
}

/// Parse `export type Tier<Cap>Value = "A" | "B";` unions from `Tier.ts`.
pub fn Extract_Tier_Unions(
	Source:&str,
) -> Result<BTreeMap<String, BTreeSet<String>>, String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::File::Fn(&Allocator, Source, "Tier.ts");

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"Tier.ts: {}",
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).join("; ")
		));
	}

	let mut Visitor = Tier_Unions_Visitor { Unions:BTreeMap::new() };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Visitor);

	Ok(Visitor.Unions)
}

struct Tier_Defaults_Visitor {
	Defaults:BTreeMap<String, Tier_Pick>,
}

impl<'a> Visit<'a> for Tier_Defaults_Visitor {
	fn visit_object_property(&mut self, It:&ObjectProperty<'a>) {
		if let Expression::CallExpression(Call) = &It.value {
			if let Expression::Identifier(Callee) = &Call.callee {
				if Callee.name.as_str() == "Pick" {
					let Capability = match &It.key {
						PropertyKey::StaticIdentifier(Key) => {
							Some(Key.name.to_string())
						},

						PropertyKey::StaticStringLiteral(Key) => {
							Key.value.as_str().map(str::to_string)
						},

						_ => None,
					};

					let Key = match Call.arguments.first() {
						Some(Argument::StringLiteral(Text)) => {
							Text.value.as_str().map(str::to_string)
						},

						_ => None,
					};

					let Default = match Call.arguments.get(1) {
						Some(Argument::StringLiteral(Text)) => {
							Text.value.as_str().map(str::to_string)
						},

						_ => None,
					};

					if let (
						Some(Capability),
						Some(Key),
						Some(Default),
						Some(Type_Name),
					) = (
						Capability,
						Key,
						Default,
						Call.type_arguments
							.as_ref()
							.and_then(|Arguments| Arguments.params.first())
							.and_then(|Param| {
								match Param {
									TSType::TSTypeReference(Reference) => {
										match &Reference.type_name {
											TSTypeName::IdentifierReference(
												Ident,
											) => Some(Ident.name.to_string()),

											_ => None,
										}
									},

									_ => None,
								}
							})
							.and_then(|Name| {
								Name.strip_prefix("Tier")
									.and_then(|Rest| Rest.strip_suffix("Value"))
									.map(str::to_string)
							}),
					) {
						self.Defaults.insert(
							Capability,
							Tier_Pick { Default, Key, Type_Name },
						);
					}
				}
			}
		}

		walk::walk_object_property(self, It);
	}
}

/// Parse the `Pick<TierXValue>("X", "Default", …)` rows from `Tier.ts`.
pub fn Extract_Tier_Defaults(
	Source:&str,
) -> Result<BTreeMap<String, Tier_Pick>, String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::File::Fn(&Allocator, Source, "Tier.ts");

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"Tier.ts: {}",
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).join("; ")
		));
	}

	let mut Visitor = Tier_Defaults_Visitor { Defaults:BTreeMap::new() };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Visitor);

	Ok(Visitor.Defaults)
}

struct Channel_Route_Visitor {
	Routes:BTreeMap<String, String>,
}

impl<'a> Visit<'a> for Channel_Route_Visitor {
	fn visit_variable_declarator(&mut self, It:&VariableDeclarator<'a>) {
		if let BindingPattern::BindingIdentifier(Ident) = &It.id {
			if Ident.name.as_str().starts_with("ChannelRouteTier") {
				if let Some(Expression::ObjectExpression(Object)) = &It.init {
					for Property in &Object.properties {
						let ObjectPropertyKind::ObjectProperty(Property) =
							Property
						else {
							continue;
						};

						let Key = match &Property.key {
							PropertyKey::StaticIdentifier(Key) => {
								Some(Key.name.to_string())
							},

							PropertyKey::StaticStringLiteral(Key) => {
								Key.value.as_str().map(str::to_string)
							},

							_ => None,
						};

						if let (Some(Key), Some(Value)) = (
							Key,
							match &Property.value {
								Expression::StringLiteral(Text) => {
									Text.value.as_str().map(str::to_string)
								},

								_ => None,
							},
						) {
							self.Routes.insert(Key, Value);
						}
					}
				}
			}
		}

		walk::walk_variable_declarator(self, It);
	}
}

/// Parse `ChannelRouteTier` prefix → capability name from `ChannelRouteMap.ts`.
pub fn Extract_Channel_Route_Tier(
	Source:&str,
) -> Result<BTreeMap<String, String>, String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		Source,
		"ChannelRouteMap.ts",
	);

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"ChannelRouteMap.ts: {}",
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).join("; ")
		));
	}

	let mut Visitor = Channel_Route_Visitor { Routes:BTreeMap::new() };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Visitor);

	Ok(Visitor.Routes)
}

struct Resolve_Visitor {
	Flags:Resolve_Flags,
}

fn Is_Out_Row_Define(Expr:&Expression<'_>) -> bool {
	match Expr {
		Expression::StaticMemberExpression(Member) => {
			Is_Ident(&Member.object, "Row")
				&& Member.property.name.as_str() == "Define"
		},

		_ => false,
	}
}

fn Is_Row_Member(Expr:&Expression<'_>, Property:&str) -> bool {
	match Expr {
		Expression::StaticMemberExpression(Member) => {
			Is_Ident(&Member.object, "Row")
				&& Member.property.name.as_str() == Property
		},

		_ => false,
	}
}

impl<'a> Visit<'a> for Resolve_Visitor {
	fn visit_computed_member_expression(
		&mut self,

		It:&ComputedMemberExpression<'a>,
	) {
		if Is_Ident(&It.object, "Env") {
			if let Expression::StringLiteral(Key) = &It.expression {
				if Key.value.as_str() == Some("__LAND_DEFINES__") {
					self.Flags.Env_Land_Defines = true;
				}
			}
		}

		walk::walk_computed_member_expression(self, It);
	}

	fn visit_for_of_statement(&mut self, It:&ForOfStatement<'a>) {
		if Is_Ident(&It.right, "DefineTable") {
			self.Flags.Iterates_Table = true;
		}

		walk::walk_for_of_statement(self, It);
	}

	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if Is_Ident(&It.callee, "DecodeBoundaryJSON") {
			if let Some(Argument::Identifier(Ident)) = It.arguments.first() {
				if Ident.name.as_str() == "Raw" {
					self.Flags.Decode_Boundary_Raw = true;
				}
			}
		}

		walk::walk_call_expression(self, It);
	}

	fn visit_assignment_expression(
		&mut self,

		It:&Syntactic::TypeScript::Oxc::Ast::ast::AssignmentExpression<'a>,
	) {
		if let AssignmentTarget::ComputedMemberExpression(Left) = &It.left {
			if Is_Ident(&Left.object, "Out")
				&& Is_Out_Row_Define(&Left.expression)
			{
				match &It.right {
					Expression::CallExpression(Call) => {
						if Is_Ident(&Call.callee, "String") {
							if matches!(Call.arguments.first(), Some(Argument::Identifier(Ident)) if Ident.name.as_str() == "Dev")
							{
								self.Flags.Dev_Bare = true;
							}
						}

						if Is_Member(&Call.callee, "JSON", "stringify") {
							match Call.arguments.first() {
								Some(Argument::Identifier(Ident))
									if Ident.name.as_str() == "Increment" =>
								{
									self.Flags.Increment_JSON = true;
								},

								Some(Argument::LogicalExpression(Logical)) => {
									if Logical.operator
										== LogicalOperator::Coalesce
										&& matches!(&Logical.left, Expression::ComputedMemberExpression(Env) if Is_Ident(&Env.object, "Env") && Is_Row_Member(&Env.expression, "Env"))
										&& Is_Row_Member(
											&Logical.right,
											"Default",
										) {
										self.Flags.Env_JSON = true;
									}
								},

								_ => {},
							}
						}
					},

					_ => {},
				}
			}
		}

		walk::walk_assignment_expression(self, It);
	}
}

/// Read the `ResolveDefines` invariants from `Defines.ts` AST nodes.
pub fn Extract_Resolve_Flags(Source:&str) -> Result<Resolve_Flags, String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		Source,
		"Defines.ts",
	);

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"Defines.ts: {}",
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).join("; ")
		));
	}

	let mut Visitor = Resolve_Visitor { Flags:Resolve_Flags::default() };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Visitor);

	Ok(Visitor.Flags)
}

struct Define_Block_Visitor {
	Flags:Sky_Define_Flags,
}

impl<'a> Visit<'a> for Define_Block_Visitor {
	fn visit_object_property(&mut self, It:&ObjectProperty<'a>) {
		let Key = match &It.key {
			PropertyKey::StaticIdentifier(Key) => Some(Key.name.as_str()),

			PropertyKey::StaticStringLiteral(Key) => Key.value.as_str(),

			_ => None,
		};

		match Key {
			Some("__LAND_ROUTE__")
				if Is_JSON_Stringify(&It.value, "BakedRoute") =>
			{
				self.Flags.Land_Route = true;
			},

			Some("__LandTier_Shim__")
				if Is_JSON_Stringify(&It.value, "BakedTierShim") =>
			{
				self.Flags.Land_Tier_Shim = true;
			},

			_ => {},
		}

		walk::walk_object_property(self, It);
	}

	fn visit_spread_element(&mut self, It:&SpreadElement<'a>) {
		if let Expression::CallExpression(Call) = &It.argument {
			if Is_Ident(&Call.callee, "ResolveDefines") {
				if Call
					.arguments
					.first()
					.is_some_and(Argument_Is_Environment_Owner)
				{
					self.Flags.Spreads_Resolve = true;
				}
			}
		}

		walk::walk_spread_element(self, It);
	}

	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if Is_Member(&It.callee, "Object", "entries") {
			if let Some(Argument::StaticMemberExpression(Member)) =
				It.arguments.first()
			{
				if Is_Ident(&Member.object, "BakedRoute")
					&& Member.property.name.as_str() == "Tiers"
				{
					self.Flags.Tier_Entries = true;
				}
			}
		}

		walk::walk_call_expression(self, It);
	}

	fn visit_template_literal(&mut self, It:&TemplateLiteral<'a>) {
		if It.quasis.first().map(|Each| Each.value.raw.as_str()).unwrap_or("")
			== "import.meta.env.Tier"
		{
			if let Some(Expression::Identifier(Ident)) = It.expressions.first()
			{
				if Ident.name.as_str() == "Capability" {
					self.Flags.Tier_Template = true;
				}
			}
		}

		walk::walk_template_literal(self, It);
	}
}

struct Define_Block_Finder {
	Flags:Option<Sky_Define_Flags>,
}

impl<'a> Visit<'a> for Define_Block_Finder {
	fn visit_object_property(&mut self, It:&ObjectProperty<'a>) {
		if matches!(&It.key, PropertyKey::StaticIdentifier(Key) if Key.name.as_str() == "define")
		{
			if let Expression::ObjectExpression(Object) = &It.value {
				if self.Flags.is_none() {
					let mut Inner = Define_Block_Visitor {
						Flags:Sky_Define_Flags::default(),
					};

					Inner.visit_object_expression(Object);

					self.Flags = Some(Inner.Flags);
				}
			}
		}

		walk::walk_object_property(self, It);
	}
}

/// Read the `define: { ... }` flags of `astro.config.ts`; `None` when the
/// block is absent.
pub fn Extract_Sky_Define_Flags(
	Source:&str,
) -> Result<Option<Sky_Define_Flags>, String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		Source,
		"astro.config.ts",
	);

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"astro.config.ts: {}",
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).join("; ")
		));
	}

	let mut Visitor = Define_Block_Finder { Flags:None };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Visitor);

	Ok(Visitor.Flags)
}

struct Shim_Fallback_Visitor {
	Found:bool,
}

impl<'a> Visit<'a> for Shim_Fallback_Visitor {
	fn visit_logical_expression(
		&mut self,

		It:&Syntactic::TypeScript::Oxc::Ast::ast::LogicalExpression<'a>,
	) {
		if It.operator == LogicalOperator::Coalesce {
			if (match &It.left {
				Expression::ComputedMemberExpression(Computed) => {
					(Is_Ident(&Computed.object, "BakedRoute")
						|| Is_Member(&Computed.object, "BakedRoute", "Tiers"))
						&& matches!(&Computed.expression, Expression::StringLiteral(Key) if Key.value.as_str() == Some("Shim"))
				},

				_ => false,
			}) || match &It.left {
				Expression::ComputedMemberExpression(Computed) => {
					Is_Member(&Computed.object, "BakedRoute", "Tiers")
						&& matches!(&Computed.expression, Expression::StringLiteral(Key) if Key.value.as_str() == Some("Shim"))
				},

				_ => false,
			} && matches!(&It.right, Expression::StringLiteral(Text) if Text.value.as_str() == Some("None"))
			{
				self.Found = true;
			}
		}

		walk::walk_logical_expression(self, It);
	}
}

struct Baked_Visitor {
	Flags:Sky_Baked_Flags,
}

impl<'a> Visit<'a> for Baked_Visitor {
	fn visit_variable_declarator(&mut self, It:&VariableDeclarator<'a>) {
		if let BindingPattern::BindingIdentifier(Ident) = &It.id {
			match Ident.name.as_str() {
				"BakedRoute" => {
					if let Some(Expression::CallExpression(Call)) = &It.init {
						if Is_Ident(&Call.callee, "ResolveRoute")
							&& Call
								.arguments
								.first()
								.is_some_and(Argument_Is_Environment_Owner)
						{
							self.Flags.Baked_Route = true;
						}
					}
				},

				"BakedTierShim" => {
					if let Some(Init) = &It.init {
						let mut Finder = Shim_Fallback_Visitor { Found:false };

						Finder.visit_expression(Init);

						if Finder.Found {
							self.Flags.Tier_Shim_Fallback = true;
						}
					}
				},

				_ => {},
			}
		}

		walk::walk_variable_declarator(self, It);
	}
}

/// Read the `BakedRoute` / `BakedTierShim` invariants from `astro.config.ts`.
pub fn Extract_Sky_Baked_Flags(Source:&str) -> Result<Sky_Baked_Flags, String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		Source,
		"astro.config.ts",
	);

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"astro.config.ts: {}",
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).join("; ")
		));
	}

	let mut Visitor = Baked_Visitor { Flags:Sky_Baked_Flags::default() };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Visitor);

	Ok(Visitor.Flags)
}

// ---------------------------------------------------------------------------
// Additional syn extractors: runtime Rust calls, Tauri plugins, fact tables
// ---------------------------------------------------------------------------

/// One runtime Rust call/path hit with its 1-based line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Runtime_Rust_Hit {
	/// Pattern id, spelled like the JavaScript validator's ids.
	pub ID:String,

	/// 1-based line number from the syn/proc-macro2 span.
	pub Line:usize,
}

struct Runtime_Rust_Visitor {
	Hits:Vec<Runtime_Rust_Hit>,

	/// Names bound by this file's own items or non-parser imports. A parser
	/// crate shares names with ordinary domain types (`Style` in the syntax
	/// highlighter), and a local binding shadows the extern crate name.
	Local:std::collections::BTreeSet<String>,

	/// Value bindings (`let`, parameters, match arms, loops, closures) that
	/// shadow a single-segment path in expression position, such as
	/// `Style.Foreground` after `let Style = StyleOf(Scope)`. They do not
	/// shadow multi-segment type/module paths like `Style::From_Crate`.
	Values:std::collections::BTreeSet<String>,
}

fn Is_Parser_Crate_Name(Name:&str) -> bool {
	Name == "Syntactic"
		|| Name == "Style"
		|| Name == "Eliminate"
		|| Name == "Typecheck"
		|| Name.starts_with("oxc_")
		|| Name.starts_with("tsrs_")
}

fn Collect_Use_Bindings(
	Tree:&syn::UseTree,

	Root:Option<&str>,

	Out:&mut std::collections::BTreeSet<String>,
) {
	match Tree {
		syn::UseTree::Path(Path) => {
			let Name = Path.ident.to_string();

			let Root = match Root {
				Some(Root) => Root.to_string(),

				None => Name.clone(),
			};

			if Is_Parser_Crate_Name(&Root) {
				return;
			}

			Collect_Use_Bindings(&Path.tree, Some(Root.as_str()), Out);
		},

		syn::UseTree::Name(Name) => {
			if !Root.map(Is_Parser_Crate_Name).unwrap_or(false) {
				Out.insert(Name.ident.to_string());
			}
		},

		syn::UseTree::Rename(Rename) => {
			if !Root.map(Is_Parser_Crate_Name).unwrap_or(false) {
				Out.insert(Rename.rename.to_string());
			}
		},

		syn::UseTree::Group(Group) => {
			for Item in &Group.items {
				Collect_Use_Bindings(Item, Root, Out);
			}
		},

		syn::UseTree::Glob(_) => {},
	}
}

struct Local_Binding_Visitor {
	Names:std::collections::BTreeSet<String>,

	Values:std::collections::BTreeSet<String>,
}

impl<'ast> syn::visit::Visit<'ast> for Local_Binding_Visitor {
	fn visit_item_struct(&mut self, Node:&'ast syn::ItemStruct) {
		self.Names.insert(Node.ident.to_string());

		syn::visit::visit_item_struct(self, Node);
	}

	fn visit_item_enum(&mut self, Node:&'ast syn::ItemEnum) {
		self.Names.insert(Node.ident.to_string());

		syn::visit::visit_item_enum(self, Node);
	}

	fn visit_item_union(&mut self, Node:&'ast syn::ItemUnion) {
		self.Names.insert(Node.ident.to_string());

		syn::visit::visit_item_union(self, Node);
	}

	fn visit_item_type(&mut self, Node:&'ast syn::ItemType) {
		self.Names.insert(Node.ident.to_string());

		syn::visit::visit_item_type(self, Node);
	}

	fn visit_item_trait(&mut self, Node:&'ast syn::ItemTrait) {
		self.Names.insert(Node.ident.to_string());

		syn::visit::visit_item_trait(self, Node);
	}

	fn visit_item_mod(&mut self, Node:&'ast syn::ItemMod) {
		self.Names.insert(Node.ident.to_string());

		syn::visit::visit_item_mod(self, Node);
	}

	fn visit_item_const(&mut self, Node:&'ast syn::ItemConst) {
		self.Names.insert(Node.ident.to_string());

		syn::visit::visit_item_const(self, Node);
	}

	fn visit_item_static(&mut self, Node:&'ast syn::ItemStatic) {
		self.Names.insert(Node.ident.to_string());

		syn::visit::visit_item_static(self, Node);
	}

	fn visit_item_fn(&mut self, Node:&'ast syn::ItemFn) {
		self.Names.insert(Node.sig.ident.to_string());

		syn::visit::visit_item_fn(self, Node);
	}

	fn visit_item_use(&mut self, Node:&'ast syn::ItemUse) {
		Collect_Use_Bindings(&Node.tree, None, &mut self.Names);

		syn::visit::visit_item_use(self, Node);
	}

	fn visit_pat_ident(&mut self, Node:&'ast syn::PatIdent) {
		self.Values.insert(Node.ident.to_string());

		syn::visit::visit_pat_ident(self, Node);
	}
}

impl<'ast> syn::visit::Visit<'ast> for Runtime_Rust_Visitor {
	fn visit_expr_call(&mut self, Node:&'ast syn::ExprCall) {
		if let syn::Expr::Path(Path) = &*Node.func {
			let Segments:Vec<String> = Path
				.path
				.segments
				.iter()
				.map(|Each| Each.ident.to_string())
				.collect();

			if Segments.len() >= 2
				&& Segments[0] == "Script"
				&& Segments[1] == "Bind"
			{
				self.Hits.push(Runtime_Rust_Hit {
					ID:String::from("Script::Bind call"),
					Line:Node.func.span().start().line,
				});
			}
		}

		syn::visit::visit_expr_call(self, Node);
	}

	fn visit_path(&mut self, Node:&'ast syn::Path) {
		if let Some(First) = Node.segments.first() {
			let Name = First.ident.to_string();

			let Shadowed = match Node.segments.len() {
				1 => self.Local.contains(&Name) || self.Values.contains(&Name),

				_ => self.Local.contains(&Name),
			};

			if Is_Parser_Crate_Name(&Name) && !Shadowed {
				self.Hits.push(Runtime_Rust_Hit {
					ID:String::from("Syntactic/Style/Eliminate/oxc/tsrs call"),
					Line:Node.span().start().line,
				});
			}

			if Node.segments.len() >= 2
				&& Name == "Rest"
				&& Node.segments[1].ident == "Transpile"
			{
				self.Hits.push(Runtime_Rust_Hit {
					ID:String::from("Rest::Transpile call"),
					Line:Node.span().start().line,
				});
			}
		}

		syn::visit::visit_path(self, Node);
	}

	fn visit_use_tree(&mut self, Node:&'ast syn::UseTree) {
		match Node {
			syn::UseTree::Path(Path) => {
				let Name = Path.ident.to_string();

				if Is_Parser_Crate_Name(&Name) && !self.Local.contains(&Name) {
					self.Hits.push(Runtime_Rust_Hit {
						ID:String::from(
							"Syntactic/Style/Eliminate/oxc/tsrs call",
						),
						Line:Path.ident.span().start().line,
					});
				}

				if Name == "Rest" {
					if let syn::UseTree::Path(Inner) = &*Path.tree {
						if Inner.ident == "Transpile" {
							self.Hits.push(Runtime_Rust_Hit {
								ID:String::from("Rest::Transpile call"),
								Line:Inner.ident.span().start().line,
							});
						}
					}
				}

				syn::visit::Visit::visit_use_tree(self, &Path.tree);
			},

			syn::UseTree::Group(Group) => {
				for Item in &Group.items {
					self.visit_use_tree(Item);
				}
			},

			_ => {},
		}
	}
}

/// Find runtime Rust calls into parser crates, `Script::Bind(` and
/// `Rest::Transpile` with syn, one hit per line in pattern-priority order.
pub fn Extract_Runtime_Rust_Hits(
	Source:&str,
) -> Result<Vec<Runtime_Rust_Hit>, String> {
	let File = syn::parse_file(Source)
		.map_err(|Error| format!("runtime source: {Error}"))?;

	let mut Bindings = Local_Binding_Visitor {
		Names:std::collections::BTreeSet::new(),

		Values:std::collections::BTreeSet::new(),
	};

	syn::visit::Visit::visit_file(&mut Bindings, &File);

	let mut Visitor = Runtime_Rust_Visitor {
		Hits:Vec::new(),

		Local:Bindings.Names,

		Values:Bindings.Values,
	};

	syn::visit::Visit::visit_file(&mut Visitor, &File);

	let mut Hits = Visitor.Hits;

	Hits.sort_by_key(|Each| {
		let Priority = match Each.ID.as_str() {
			"Syntactic/Style/Eliminate/oxc/tsrs call" => 0,

			"Script::Bind call" => 1,

			_ => 2,
		};

		(Each.Line, Priority)
	});

	let mut Seen:std::collections::BTreeSet<usize> =
		std::collections::BTreeSet::new();

	Hits.retain(|Each| Seen.insert(Each.Line));

	Ok(Hits)
}

struct Tauri_Plugin_Visitor {
	Plugins:BTreeSet<String>,
}

impl<'ast> syn::visit::Visit<'ast> for Tauri_Plugin_Visitor {
	fn visit_path(&mut self, Node:&'ast syn::Path) {
		if let Some(First) = Node.segments.first() {
			if let Some(Rest) =
				First.ident.to_string().strip_prefix("tauri_plugin_")
			{
				self.Plugins
					.insert(format!("tauri-plugin-{}", Rest.replace('_', "-")));
			}
		}

		syn::visit::visit_path(self, Node);
	}
}

/// Collect `tauri_plugin_*` crate references from a Rust source file.
pub fn Extract_Tauri_Plugins(Source:&str) -> Result<BTreeSet<String>, String> {
	let File = syn::parse_file(Source)
		.map_err(|Error| format!("tauri plugin source: {Error}"))?;

	let mut Visitor = Tauri_Plugin_Visitor { Plugins:BTreeSet::new() };

	syn::visit::Visit::visit_file(&mut Visitor, &File);

	Ok(Visitor.Plugins)
}

fn Collect_Table_Macro_Names(
	Tokens:proc_macro2::TokenStream,

	Out:&mut Vec<String>,
) {
	let List:Vec<proc_macro2::TokenTree> = Tokens.into_iter().collect();

	let mut Index = 0usize;

	while Index < List.len() {
		match &List[Index] {
			proc_macro2::TokenTree::Ident(Ident)
				if Ident.to_string() == "Table" =>
			{
				if let Some(proc_macro2::TokenTree::Punct(Punct)) =
					List.get(Index + 1)
				{
					if Punct.as_char() == '!' {
						if let Some(proc_macro2::TokenTree::Group(Group)) =
							List.get(Index + 2)
						{
							if Group.delimiter()
								== proc_macro2::Delimiter::Parenthesis
							{
								if let Some(proc_macro2::TokenTree::Literal(
									Literal,
								)) = {
									let Eliminated:Vec<proc_macro2::TokenTree> =
										Group.stream().into_iter().collect();

									Eliminated
								}
								.first()
								{
									let Text = Literal.to_string();

									if Text.starts_with('"')
										&& Text.ends_with('"')
										&& Text.len() >= 2
									{
										Out.push(
											Text[1..Text.len() - 1].to_string(),
										);
									}
								}
							}
						}
					}
				}

				Index += 1;
			},

			proc_macro2::TokenTree::Group(Group) => {
				Collect_Table_Macro_Names(Group.stream(), Out);

				Index += 1;
			},

			_ => {
				Index += 1;
			},
		}
	}
}

/// Derive the fact-table file names emitted by Rest's `FactTable/Tree.rs` by
/// reading its `Table!("<name>", …)` macro invocations as tokens.
pub fn Extract_Fact_Table_Names(Source:&str) -> Result<Vec<String>, String> {
	let File = syn::parse_file(Source)
		.map_err(|Error| format!("FactTable/Tree.rs: {Error}"))?;

	let mut Out:Vec<String> = Vec::new();

	// The `Table!` invocations live inside `pub fn Fn`, not at file top level:
	// walk the whole token tree so nested macro calls are found too.
	Collect_Table_Macro_Names(
		quote::ToTokens::to_token_stream(&File),
		&mut Out,
	);

	Out.sort();

	Out.dedup();

	Ok(Out)
}

// ---------------------------------------------------------------------------
// JSON literal helper
// ---------------------------------------------------------------------------

fn Is_Number_Literal(Value:&str) -> bool {
	let Bytes = Value.as_bytes();

	let mut Index = 0usize;

	if Index < Bytes.len() && Bytes[Index] == b'-' {
		Index += 1;
	}

	let Start_Digits = Index;

	while Index < Bytes.len() && Bytes[Index].is_ascii_digit() {
		Index += 1;
	}

	if Index == Start_Digits {
		return false;
	}

	if Index < Bytes.len() && Bytes[Index] == b'.' {
		Index += 1;

		let Fraction_Start = Index;

		while Index < Bytes.len() && Bytes[Index].is_ascii_digit() {
			Index += 1;
		}

		if Index == Fraction_Start {
			return false;
		}
	}

	Index == Bytes.len()
}

/// Whether a knowledge-DCE define value is a JSON or JavaScript literal.
pub fn Is_Js_Literal(Value:&serde_json::Value) -> bool {
	let serde_json::Value::String(Text) = Value else {
		return false;
	};

	if serde_json::from_str::<serde_json::Value>(Text).is_ok() {
		return true;
	}

	matches!(Text.as_str(), "true" | "false" | "null" | "undefined")
		|| Is_Number_Literal(Text)
}

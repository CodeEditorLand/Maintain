//! # Derivation::GroveAPIBridge: Grove built-in API method rows from upstream vscode.d.ts surface facts and typed policy
//!
//! ## Contract
//!
//! - `Rows(Root) -> Result<Vec<Row>, String>`: reads the typed
//!   `Store::Upstream::VSCodeDTSSurface` rows from `Target/Knowledge.redb` and
//!   derives one built-in method row per upstream namespace function, property,
//!   variable or event in surface source-index order (events become `Event`,
//!   all other value members become `Api`; overloads keep the first surface row
//!   and `Policy::Exclusions` members are dropped); appends one row per
//!   `Policy::Rows` policy row for the bridge and handle surfaces upstream does
//!   not expose. Every derived row records the
//!   `Upstream.VSCodeDTSSurface/<Index:05>` origin and the leading upstream
//!   JSDoc summary; every policy row records the
//!   `Grove.APIBridge.Policy/<Name>` origin and its policy description.
//! - `Domain` implements `Hosted::Derivation::Domain` id
//!   `Maintain.GroveAPIBridge` version `grove-api-bridge/1`: `Fingerprint` keys
//!   on the domain identity, the `VSCodeDTSSurface` row set and the typed
//!   policy rows; `Derive` returns the typed rows and the rendered
//!   `Element/Grove/Configuration/Generated/BuiltinMethods.rs` projection
//!   (`quote!` rows under a generated-file header through
//!   `Hosted::Code::Try_Pretty`); `Artifacts` emits that one file; `Provenance`
//!   stamps the canonical `Land.Certificate/1` fields.
//! - `MUST` derive namespace members only from the upstream surface fact rows
//!   and keep the bridge, handle and absent-from-surface members as declared
//!   `Policy::Rows` rows (mechanism: `Rows` iterates the fact rows and
//!   `Policy::Rows`).
//! - Refuses an unreadable fact store, an empty surface, an empty or unknown
//!   surface member kind, a missing JSDoc summary, an invalid policy, a
//!   duplicate row name, an empty row set and a projection the strict renderer
//!   refuses as `Err` naming the cause.
//!
//! ## Limits
//!
//! - Derives and renders only; `Machine::Emit` owns the write-if-changed step
//!   and `Maintain Validate`/the `derivations` validator owns freshness.
//! - Upstream JSDoc summaries are flattened to their first paragraph; handle
//!   method descriptions stay typed Grove policy.

/// Stable derivation domain id.
pub const Domain_ID: &str = "Maintain.GroveAPIBridge";

/// Derivation version; bump when rows or the projection can change.
pub const Domain_Version: &str = "grove-api-bridge/1";

/// Exact catalog command that regenerates the projection.
pub const Regen_Command: &str = "cargo run -q -p Maintain -- Derivations Emit --Only Maintain.GroveAPIBridge";

/// Generated Grove built-in API method projection path relative to the Land
/// root.
pub const Target: &str =
	"Element/Grove/Configuration/Generated/BuiltinMethods.rs";

/// Provenance producer stamped on the generated projection.
pub const Producer: &str = "Maintain GroveAPIBridge";

/// Output schema label of the generated projection.
pub const Output_Schema: &str = "land.grove-api-bridge-rows/1";

// Closed built-in API method family shared with the generated Grove rows.
Common::Notice::Define_Closed_Module!(
	Shape,
	Default = Api,
	Bridge,
	Api,
	Event,
	Handle
);

/// Typed input of the Grove APIBridge derivation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {
	/// Land repository root.
	pub Root: PathBuf,
}

/// One derived built-in API method row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
	/// Built-in method name as dispatched by `DispatchBuiltin`.
	pub Name: String,

	/// One-line method description surfaced by `GetMethods`.
	pub Description: String,

	/// Built-in method family.
	pub Shape: Shape::Enum,

	/// Provenance identity of this row.
	pub Origin: String,
}

/// Typed output of the Grove APIBridge derivation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
	/// Derived built-in API method rows in registration order.
	pub Rows: Vec<Row>,

	/// Rendered generated `BuiltinMethods.rs` projection text.
	pub Rust_Text: String,

	/// Number of rows derived from upstream surface facts.
	pub Upstream: usize,

	/// Number of rows declared as Grove policy.
	pub Policy: usize,
}

/// The Grove APIBridge derivation domain registered with `Hosted::Derivation`.
pub struct Domain;

impl Hosted::Derivation::Domain for Domain {
	type Input = Input;

	type Output = Output;

	const ID: &'static str = Domain_ID;

	const VERSION: &'static str = Domain_Version;

	fn Fingerprint(
		Input: &Self::Input,
	) -> Result<Hosted::Derivation::Fingerprint, Hosted::Derivation::Error>
	{
		let Store_Path =
			Input.Root.join(Common::Profile::Layout::Build::StoreFile::Const);

		let Surface = Store::Upstream::VSCodeDTSSurface::Read(&Store_Path)
			.map_err(|Why| {
				Hosted::Derivation::Error::Fn(
					Self::ID,
					format!("grove api bridge: surface facts not read: {Why}"),
				)
			})?;

		Policy::Validate()
			.map_err(|Why| Hosted::Derivation::Error::Fn(Self::ID, Why))?;

		let mut Fp = Hosted::Derivation::Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Self::VERSION);

		for Each in &Surface {
			Fp.Text(&Each.Index.to_string());

			Fp.Text(&Each.Namespace);

			Fp.Text(&Each.Name);

			Fp.Text(&Each.Kind);

			Fp.Text(&Each.Documentation);
		}

		for Each in Policy::Rows {
			Fp.Text(Each.Name);

			Fp.Text(Each.Description);

			Fp.Text(Each.Shape.As_Str());
		}

		for Each in Policy::Exclusions {
			Fp.Text(Each.Name);

			Fp.Text(Each.Reason);
		}

		Ok(Fp)
	}

	fn Derive(
		Input: &Self::Input,

		_Context: &Hosted::Derivation::Context<'_>,
	) -> Result<Self::Output, Hosted::Derivation::Error> {
		let Derived_Rows = Rows(&Input.Root)
			.map_err(|Why| Hosted::Derivation::Error::Fn(Self::ID, Why))?;

		let Rust_Text = Render(&Derived_Rows)
			.map_err(|Why| Hosted::Derivation::Error::Fn(Self::ID, Why))?;

		let Upstream = Derived_Rows
			.iter()
			.filter(|Each| {
				Each.Origin.starts_with("Upstream.VSCodeDTSSurface/")
			})
			.count();

		let Policy_Count = Derived_Rows.len() - Upstream;

		Ok(Output {
			Rows: Derived_Rows,
			Rust_Text,
			Upstream,
			Policy: Policy_Count,
		})
	}

	fn Provenance(
		_Input: &Self::Input,

		Output: &Self::Output,

		Certificate: &mut Hosted::Derivation::Certificate,
	) {
		Certificate.Generator = Producer.to_string();

		Certificate.Regen = Regen_Command.to_string();

		Certificate.Policy = "CheckedIn".to_string();

		Certificate
			.Metadata
			.insert(String::from("Rows"), serde_json::json!(Output.Rows.len()));

		Certificate.Metadata.insert(
			String::from("Upstream"),
			serde_json::json!(Output.Upstream),
		);

		Certificate
			.Metadata
			.insert(String::from("Policy"), serde_json::json!(Output.Policy));

		Certificate
			.Metadata
			.insert(String::from("Schema"), serde_json::json!(Output_Schema));
	}

	fn Artifacts(
		_Input: &Self::Input,

		Output: &Self::Output,
	) -> Vec<Hosted::Derivation::Artifact> {
		vec![Hosted::Derivation::Artifact::New(
			Target,
			Output.Rust_Text.clone(),
		)]
	}
}

/// Derives the built-in API method rows from the upstream surface facts and the
/// typed policy.
///
/// # Errors
///
/// Returns a message when the policy is invalid, the upstream surface fact is
/// unreadable or empty, a value member has no JSDoc summary, a policy name
/// repeats a row or no rows derive.
pub fn Rows(Root: &Path) -> Result<Vec<Row>, String> {
	Policy::Validate()?;

	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Surface = Store::Upstream::VSCodeDTSSurface::Read(&Store_Path)
		.map_err(|Why| {
			format!("grove api bridge: surface facts not read: {Why}")
		})?;

	if Surface.is_empty() {
		return Err(String::from(
			"grove api bridge: the upstream VSCodeDTSSurface fact table is empty",
		));
	}

	let mut Out: Vec<Row> = Vec::new();

	let mut Seen: Vec<String> = Vec::new();

	for Each in &Surface {
		let Kind = Each.Kind.as_str();

		let Name = format!("{}.{}", Each.Namespace, Each.Name);

		match Kind {
			"function" | "property" | "variable" | "event" => {},

			"interface" | "class" | "enum" | "type" | "namespace" => continue,

			"" => {
				return Err(format!(
					"grove api bridge: surface member `{Name}` has no declared kind; refresh the Rest VSCodeDTSSurface facts"
				));
			},

			_ => {
				return Err(format!(
					"grove api bridge: surface member `{Name}` has unknown kind `{Kind}`"
				));
			},
		}

		if Policy::Exclusions.iter().any(|Row| Row.Name == Name.as_str()) {
			continue;
		}

		if Seen.iter().any(|Existing| Existing.as_str() == Name.as_str()) {
			continue;
		}

		let Description = Summary(&Each.Documentation);

		if Description.is_empty() {
			return Err(format!(
				"grove api bridge: upstream member `{Name}` has no JSDoc summary"
			));
		}

		let Row_Shape = match Kind {
			"event" => Shape::Enum::Event,

			_ => Shape::Enum::Api,
		};

		let Origin = format!("Upstream.VSCodeDTSSurface/{:05}", Each.Index);

		Seen.push(Name.clone());

		Out.push(Row { Name, Description, Shape: Row_Shape, Origin });
	}

	for Each in Policy::Rows {
		if Seen.iter().any(|Existing| Existing.as_str() == Each.Name) {
			return Err(format!(
				"grove api bridge: policy `{}` repeats a derived or policy method name",
				Each.Name
			));
		}

		Out.push(Row {
			Name: Each.Name.to_string(),

			Description: Each.Description.to_string(),

			Shape: Each.Shape,

			Origin: format!("Grove.APIBridge.Policy/{}", Each.Name),
		});

		Seen.push(Each.Name.to_string());
	}

	if Out.is_empty() {
		return Err(String::from(
			"grove api bridge: no built-in API method rows derived",
		));
	}

	Ok(Out)
}

/// Renders the generated Grove `BuiltinMethods.rs` projection from the derived
/// rows.
///
/// # Errors
///
/// Returns a message when the strict Rust renderer refuses the generated
/// tokens.
pub fn Render(Rows: &[Row]) -> Result<String, String> {
	let mut Row_Tokens: Vec<TokenStream> = Vec::with_capacity(Rows.len());

	for Row in Rows {
		let Name = Row.Name.as_str();

		let Description = Row.Description.as_str();

		let Shape_Ident = Hosted::Code::Ident::Fn(Row.Shape.As_Str());

		let Origin = Row.Origin.as_str();

		Row_Tokens.push(quote! {
			Row {
				Name:#Name,
				Description:#Description,
				Shape:Shape::Enum::#Shape_Ident,
				Origin:#Origin,
			}
		});
	}

	let Tokens = quote! {
		/// Every built-in API method row from upstream `vscode.d.ts` surface facts and the typed Grove policy, in registration order.
		pub const Const_Rows:&[Row] = &[
			#(#Row_Tokens),*
		];
	};

	let Header = "// # Grove::Generated::BuiltinMethods: generated built-in API method rows\n\
//\n\
// ## Contract\n\
//\n\
// - `Const_Rows`: every built-in API method row derived from upstream\n\
//   `vscode.d.ts` surface facts and the typed Grove policy, in registration\n\
//   order; each row carries `Name`, `Description`, `Shape` and `Origin`.\n\
//\n\
// ## Limits\n\
//\n\
// - Data only: the including `BuiltinMethods` module owns `Row`, `Shape`,\n\
//   `Table`, `Const`, `Rows()` and `Validate`.\n\
// - Generated; do not edit by hand. Regenerate with\n\
//   `cargo run -q -p Maintain -- Derivations Emit --Only Maintain.GroveAPIBridge`.\n\
// Generated by Maintain Derivation::GroveAPIBridge; do not edit.\n\
// Source: Element/Maintain/Configuration/Source/Derivation/GroveAPIBridge.rs\n\
// Schema: land.grove-api-bridge-rows/1";

	let Formatted = Hosted::Code::Try_Pretty::Fn(Tokens).map_err(|Why| {
		format!("grove api bridge: generated projection does not render: {Why}")
	})?;

	Ok(format!("{Header}\n\n{Formatted}"))
}

/// Flattens one raw upstream JSDoc block into its first-paragraph summary.
fn Summary(Documentation: &str) -> String {
	let Text = Documentation.trim();

	let Some(Text) = Text.strip_prefix("/**") else {
		return String::new();
	};

	let Text = Text.strip_suffix("*/").unwrap_or(Text);

	let mut Lines: Vec<&str> = Vec::new();

	for Line in Text.lines() {
		let mut Each = Line.trim_start();

		if let Some(Rest) = Each.strip_prefix('*') {
			Each = Rest.trim_start();
		}

		let Each = Each.trim_end();

		if Each.is_empty() {
			if !Lines.is_empty() {
				break;
			}

			continue;
		}

		if Each.starts_with('@') {
			break;
		}

		Lines.push(Each);
	}

	Links(&Lines.join(" "))
}

/// Resolves `{@link target label}` tags in one JSDoc summary.
fn Links(Text: &str) -> String {
	let mut Out = String::new();

	let mut Rest = Text;

	loop {
		let mut At = None;

		for (Offset, _) in Rest.char_indices() {
			if Rest[Offset..].starts_with("{@") {
				At = Some(Offset);

				break;
			}
		}

		let Some(Start) = At else {
			Out.push_str(Rest);

			break;
		};

		let mut Close = None;

		for (Offset, Character) in Rest[Start..].char_indices() {
			if Character == '}' {
				Close = Some(Start + Offset);

				break;
			}
		}

		let Some(End) = Close else {
			Out.push_str(Rest);

			break;
		};

		Out.push_str(&Rest[..Start]);

		let Tag = &Rest[Start + 2..End];

		let mut Words = Tag.split_whitespace();

		match Words.next() {
			Some("link" | "linkcode" | "linkplain") => {
				let Target_Text = Words.next().unwrap_or("");

				let Label: Vec<&str> = Words.collect();

				if Label.is_empty() {
					let Leaf =
						Target_Text.rsplit('/').next().unwrap_or(Target_Text);

					let Leaf = Leaf.rsplit('#').next().unwrap_or(Leaf);

					let Leaf = Leaf.rsplit('.').next().unwrap_or(Leaf);

					Out.push_str(Leaf);
				} else {
					Out.push_str(&Label.join(" "));
				}
			},

			_ => Out.push_str(&Rest[Start..=End]),
		}

		Rest = &Rest[End + 1..];
	}

	Out.trim().to_string()
}

pub mod Policy;

use std::path::{Path, PathBuf};

use proc_macro2::TokenStream;
use quote::quote;

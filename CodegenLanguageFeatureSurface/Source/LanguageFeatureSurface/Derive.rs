//! # CodegenLanguageFeatureSurface::LanguageFeatureSurface::Derive: derive and gate the ProviderType language-feature surface map
//!
//! ## Contract
//!
//! - `LanguageFeatureSurfaceDerive`: the `ProviderType` variants in declaration
//!   order and the three emitted arm tables (`Surfaces`: variant ->
//!   `VSCodeAPI/languages/<method>`, `Provides`: variant -> `$provide*` method,
//!   `Prepares`: operation -> `$` method).
//! - `Fn(<ProviderType_Text>, <Schema>, <Protocol>, <Policy>) -> Result<Struct,
//!   String>`: parses the Common `ProviderType::DTOProviderType` variants with
//!   `syn`, finds the `ILanguageFeaturesService` schema interface, resolves the
//!   exact `languages.register*` method for each mapped schema field
//!   (`Resolve_Method`), gates every emitted identifier against the schema and
//!   the exact `ExtHostLanguageFeaturesShape` `$` methods, and returns the arm
//!   tables.
//! - Refuses malformed ProviderType source, a missing enum or interface, a
//!   missing field, an absent or ambiguous register method, a duplicate policy
//!   entry, a provide or prepare method that is not an exact shape method, and
//!   a naming-gate violation as `Err(String)`.
//!
//! ## Limits
//!
//! - Variants absent from `VariantFields` or `ProvideMethods` are skipped (they
//!   fall through to `_ => None`).
//! - Reads only the typed schema and protocol facts, the Common ProviderType
//!   source and the typed policy; no probe ledger or generated module is read.

/// One emitted match arm pair.
#[derive(Clone)]
pub struct Pair {
	/// Left side: the ProviderType variant name or the prepare operation name.
	pub Key: String,

	/// Right side: the exact surface, provide method or prepare method.
	pub Value: String,
}

/// The derived language-feature surface arm tables.
#[derive(Clone)]
pub struct LanguageFeatureSurfaceDerive {
	/// `ProviderType::DTOProviderType` variants in declaration order.
	pub Variants: Vec<String>,

	/// Variant -> exact `VSCodeAPI/languages/<method>` surface arms.
	pub Surfaces: Vec<Pair>,

	/// Variant -> exact `ExtHostLanguageFeaturesShape` provide method arms.
	pub Provides: Vec<Pair>,

	/// Prepare operation -> exact `ExtHostLanguageFeaturesShape` method arms.
	pub Prepares: Vec<Pair>,

	/// ProviderType variant -> legacy snake-case registration wire arms.
	pub Registrations: Vec<Pair>,
}

/// Derive and gate the language-feature surface arm tables.
///
/// # Errors
///
/// Returns a message when the ProviderType source, schema, protocol fact or
/// policy is invalid or a naming gate refuses an emitted identifier.
pub fn Fn(
	Provider_Type_Text: &str,

	Schema: &Store::Upstream::VSCodeSchema::Fact,

	Protocol: &Store::Upstream::VSCodeProtocol::Fact,

	Authored: &Policy::LanguageFeatureSurfacePolicy,
) -> Result<LanguageFeatureSurfaceDerive, String> {
	let Variants = Parse_Variants(Provider_Type_Text)?;

	let Interface = Schema
		.Interfaces
		.iter()
		.find(|Each| Each.Name == Constants::Interface)
		.ok_or_else(|| {
			format!(
				"language-feature surface: schema has no `{}` interface",
				Constants::Interface
			)
		})?;

	let Methods: Vec<&Store::Upstream::VSCodeSchemaMethod::Type> = Schema
		.Methods
		.iter()
		.filter(|Each| Each.Owner == "languages")
		.collect();

	let Shape_Methods = Protocol
		.Inventory
		.ShapeMethods
		.get(Constants::Shape)
		.ok_or_else(|| {
		format!(
			"language-feature surface: shape `{}` is not in the upstream protocol fact",
			Constants::Shape
		)
	})?;

	Validate_Policy(Authored, &Variants)?;

	let mut Map: BBTreeMap<String, String> = BBTreeMap::new();

	for (Variant, FieldName) in Authored.VariantFields {
		if !Variants.iter().any(|Name| Name.as_str() == *Variant) {
			continue;
		}

		let Some(Field) =
			Interface.Fields.iter().find(|Each| Each.Name == *FieldName)
		else {
			return Err(format!(
				"language-feature surface: schema missing field `{FieldName}` for ProviderType variant `{Variant}`"
			));
		};

		let Method = Resolve_Method(Field, &Methods)?;

		Map.insert(
			Field.Name.clone(),
			format!("VSCodeAPI/{}/{}", Method.Owner, Method.Name),
		);
	}

	Gate(&Map, Interface, Schema)?;

	let mut Surfaces: Vec<Pair> = Vec::new();

	for Variant in &Variants {
		let Some((_, FieldName)) = Authored
			.VariantFields
			.iter()
			.find(|(Name, _)| *Name == Variant.as_str())
		else {
			continue;
		};

		let Some(Surface) = Map.get(*FieldName) else {
			continue;
		};

		Surfaces.push(Pair { Key: Variant.clone(), Value: Surface.clone() });
	}

	let mut Provides: Vec<Pair> = Vec::new();

	for Variant in &Variants {
		let Some((_, Method)) = Authored
			.ProvideMethods
			.iter()
			.find(|(Name, _)| *Name == Variant.as_str())
		else {
			continue;
		};

		if !Shape_Methods.iter().any(|Name| Name.as_str() == *Method) {
			return Err(format!(
				"Naming gate refused: method `{Method}` for `{Variant}` is not an exact `{}` method",
				Constants::Shape
			));
		}

		Provides.push(Pair {
			Key: Variant.clone(),

			Value: (*Method).to_string(),
		});
	}

	let mut Prepares: Vec<Pair> = Vec::new();

	for (Operation, Method) in Authored.PrepareMethods {
		if !Shape_Methods.iter().any(|Name| Name.as_str() == *Method) {
			return Err(format!(
				"Naming gate refused: method `{Method}` for `{Operation}` is not an exact `{}` method",
				Constants::Shape
			));
		}

		Prepares.push(Pair {
			Key: (*Operation).to_string(),

			Value: (*Method).to_string(),
		});
	}

	let MainThread_Methods: Vec<String> = Protocol
		.Inventory
		.ShapeMethods
		.get("MainThreadLanguageFeaturesShape")
		.cloned()
		.unwrap_or_default();

	let mut Aliases: BBTreeMap<&str, &str> = BBTreeMap::new();

	for (Variant, Wire, _Reason) in Authored.LegacyWireAliases {
		Aliases.insert(*Variant, *Wire);
	}

	let mut Registrations: Vec<Pair> = Vec::new();

	for Variant in &Variants {
		let Has_Surface = Surfaces.iter().any(|Pair| Pair.Key == *Variant);

		let Has_Provide = Provides.iter().any(|Pair| Pair.Key == *Variant);

		let Has_Alias = Aliases.contains_key(Variant.as_str());

		let Snake = Snake_Case(Variant);

		let Has_Register = MainThread_Methods.iter().any(|Method| {
			let Token = Register_Token(Method);

			!Token.is_empty()
				&& (Snake == Token
					|| Snake.ends_with(&format!("_{Token}"))
					|| Token.ends_with(&format!("_{Snake}")))
		});

		if !(Has_Surface || Has_Provide || Has_Alias || Has_Register) {
			continue;
		}

		let Wire = match Aliases.get(Variant.as_str()) {
			Some(Wire) => (*Wire).to_string(),

			None => {
				match Surfaces.iter().find(|Pair| Pair.Key == *Variant) {
					Some(Pair) => {
						let Method =
							Pair.Value.rsplit('/').next().unwrap_or("");

						let Core = Method
							.strip_prefix("register")
							.unwrap_or(Method)
							.strip_suffix("Provider")
							.unwrap_or(Method);

						format!("register_{}_provider", Snake_Case(Core))
					},

					None => format!("register_{}_provider", Snake),
				}
			},
		};

		Registrations.push(Pair { Key: Variant.clone(), Value: Wire });
	}

	Ok(LanguageFeatureSurfaceDerive {
		Variants,
		Surfaces,
		Provides,
		Prepares,
		Registrations,
	})
}

fn Validate_Policy(
	Authored: &Policy::LanguageFeatureSurfacePolicy,

	Variants: &[String],
) -> Result<(), String> {
	let mut Seen_Fields: BBTreeSet<&str> = BBTreeSet::new();

	for (Variant, Field) in Authored.VariantFields {
		if Variant.is_empty() || Field.is_empty() {
			return Err(String::from(
				"LanguageFeatureSurfacePolicy.VariantFields: variant and field must be non-empty",
			));
		}

		if !Seen_Fields.insert(*Variant) {
			return Err(format!(
				"LanguageFeatureSurfacePolicy.VariantFields: duplicate variant `{Variant}`"
			));
		}

		if !Variants.iter().any(|Name| Name.as_str() == *Variant) {
			return Err(format!(
				"LanguageFeatureSurfacePolicy.VariantFields: variant `{Variant}` is not a ProviderType variant"
			));
		}
	}

	let mut Seen_Provides: BBTreeSet<&str> = BBTreeSet::new();

	for (Variant, Method) in Authored.ProvideMethods {
		if Variant.is_empty() || Method.is_empty() {
			return Err(String::from(
				"LanguageFeatureSurfacePolicy.ProvideMethods: variant and method must be non-empty",
			));
		}

		if !Seen_Provides.insert(*Variant) {
			return Err(format!(
				"LanguageFeatureSurfacePolicy.ProvideMethods: duplicate variant `{Variant}`"
			));
		}

		if !Variants.iter().any(|Name| Name.as_str() == *Variant) {
			return Err(format!(
				"LanguageFeatureSurfacePolicy.ProvideMethods: variant `{Variant}` is not a ProviderType variant"
			));
		}
	}

	let mut Seen_Prepares: BBTreeSet<&str> = BBTreeSet::new();

	for (Operation, Method) in Authored.PrepareMethods {
		if Operation.is_empty() || Method.is_empty() {
			return Err(String::from(
				"LanguageFeatureSurfacePolicy.PrepareMethods: operation and method must be non-empty",
			));
		}

		if !Seen_Prepares.insert(*Operation) {
			return Err(format!(
				"LanguageFeatureSurfacePolicy.PrepareMethods: duplicate operation `{Operation}`"
			));
		}
	}

	let mut Seen_Aliases: BBTreeSet<&str> = BBTreeSet::new();

	for (Variant, Wire, Reason) in Authored.LegacyWireAliases {
		if Variant.is_empty()
			|| Wire.is_empty()
			|| Reason.is_empty()
			|| !Wire.starts_with("register_")
			|| !Wire.ends_with("_provider")
		{
			return Err(String::from(
				"LanguageFeatureSurfacePolicy.LegacyWireAliases: variant, legacy wire (register_*_provider) and reason must be non-empty",
			));
		}

		if !Seen_Aliases.insert(*Variant) {
			return Err(format!(
				"LanguageFeatureSurfacePolicy.LegacyWireAliases: duplicate variant `{Variant}`"
			));
		}

		if !Variants.iter().any(|Name| Name.as_str() == *Variant) {
			return Err(format!(
				"LanguageFeatureSurfacePolicy.LegacyWireAliases: variant `{Variant}` is not a ProviderType variant"
			));
		}
	}

	Ok(())
}

fn Gate(
	Map: &BBTreeMap<String, String>,

	Interface: &Store::Upstream::VSCodeSchemaInterface::Type,

	Schema: &Store::Upstream::VSCodeSchema::Fact,
) -> Result<(), String> {
	let Fields: BBTreeSet<&str> =
		Interface.Fields.iter().map(|Field| Field.Name.as_str()).collect();

	let Methods: BBTreeSet<&str> = Schema
		.Methods
		.iter()
		.filter(|Method| Method.Owner == "languages")
		.map(|Method| Method.Name.as_str())
		.collect();

	let mut Violations: Vec<String> = Vec::new();

	for (Key, Surface) in Map {
		if !Fields.contains(Key.as_str()) {
			Violations
				.push(format!("map key `{Key}` is not a schema field name"));
		}

		let Method = Surface.rsplit('/').next().unwrap_or("");

		if !Methods.contains(Method) {
			Violations.push(format!(
				"surface `{Surface}` method `{Method}` is not a schema method name"
			));
		}
	}

	if Violations.is_empty() {
		Ok(())
	} else {
		Err(format!("Naming gate refused: {}", Violations.join("; ")))
	}
}

/// Resolves the exact `languages.register*Provider` method for a schema field.
fn Resolve_Method<'a>(
	Field: &Store::Upstream::VSCodeSchemaInterface::VSCodeSchemaField,

	Methods: &[&'a Store::Upstream::VSCodeSchemaMethod::Type],
) -> Result<&'a Store::Upstream::VSCodeSchemaMethod::Type, String> {
	let Exact = Register_Name(&Field.Name);

	if let Some(Method) = Methods.iter().find(|Method| Method.Name == Exact) {
		return Ok(*Method);
	}

	if let Some(Method) = Methods
		.iter()
		.find(|Method| Method.Targets.iter().any(|Target| Target == &Exact))
	{
		return Ok(*Method);
	}

	let Some(TypeArgument) = Type_Argument(&Field.Type) else {
		return Err(format!(
			"cannot derive provider type from schema field `{}` type `{}`",
			Field.Name, Field.Type
		));
	};

	let Register_Type = format!("register{TypeArgument}");

	if let Some(Method) = Methods.iter().find(|Method| {
		Method.Name == Register_Type
			|| Method.Targets.iter().any(|Target| Target == &Register_Type)
	}) {
		return Ok(*Method);
	}

	let Matches: Vec<&&Store::Upstream::VSCodeSchemaMethod::Type> = Methods
		.iter()
		.filter(|Method| {
			Method.Name.ends_with(TypeArgument)
				|| Method
					.Targets
					.iter()
					.any(|Target| Target.ends_with(TypeArgument))
		})
		.collect();

	match Matches.len() {
		1 => Ok(*Matches[0]),

		0 => {
			Err(format!(
				"schema has no register method for field `{}` (type `{}`)",
				Field.Name, Field.Type
			))
		},

		_ => {
			Err(format!(
				"schema has ambiguous register methods for field `{}` (type `{}`): {}",
				Field.Name,
				Field.Type,
				Matches
					.iter()
					.map(|Method| Method.Name.as_str())
					.collect::<Vec<_>>()
					.join(", ")
			))
		},
	}
}

/// `register` + the field name with its first character upper-cased.
fn Register_Name(Field: &str) -> String {
	let mut Chars = Field.chars();

	match Chars.next() {
		Some(First) => {
			format!("register{}{}", First.to_ascii_uppercase(), Chars.as_str())
		},

		None => "register".to_string(),
	}
}

/// Extracts the trimmed generic argument between `<` and `>`.
fn Type_Argument(Type: &str) -> Option<&str> {
	let Open = Type.find('<')?;

	let Close = Type.rfind('>')?;

	if Close <= Open + 1 {
		return None;
	}

	let Inner = Type.get(Open + 1..Close)?.trim();

	if Inner.is_empty() { None } else { Some(Inner) }
}

/// Parses the provider-type variant names with explicit discriminants from the
/// typed owner source.
///
/// The typed owner declares exactly one top-level enum, so the variant set is
/// read from that enum without naming its identifier here; a source with no
/// discriminator enum or more than one is refused.
fn Parse_Variants(Text: &str) -> Result<Vec<String>, String> {
	let File = syn::parse_file(Text).map_err(|Error| {
		format!(
			"language-feature surface: ProviderType source is not valid Rust: {Error}"
		)
	})?;

	let mut Found: Vec<Vec<String>> = Vec::new();

	for Item in File.items {
		let syn::Item::Enum(Item) = Item else {
			continue;
		};

		let Variants: Vec<String> = Item
			.variants
			.into_iter()
			.filter(|Variant| Variant.discriminant.is_some())
			.map(|Variant| Variant.ident.to_string())
			.collect();

		if !Variants.is_empty() {
			Found.push(Variants);
		}
	}

	match Found.len() {
		1 => Ok(Found.remove(0)),

		0 => {
			Err(String::from(
				"language-feature surface: ProviderType source declares no enum with explicit discriminants",
			))
		},

		_ => {
			Err(String::from(
				"language-feature surface: ProviderType source declares more than one enum with explicit discriminants",
			))
		},
	}
}

/// Snake-case a CamelCase/PascalCase identifier, keeping acronym boundaries
/// (`URIHandler` -> `uri_handler`, `ExternalURIOpener` ->
/// `external_uri_opener`).
fn Snake_Case(Text: &str) -> String {
	let Chars: Vec<char> = Text.chars().collect();

	let mut Out = String::new();

	for (Index, &Character) in Chars.iter().enumerate() {
		if Character.is_ascii_uppercase() {
			let Previous =
				if Index > 0 { Some(Chars[Index - 1]) } else { None };

			let Next = Chars.get(Index + 1).copied();

			let Boundary = match Previous {
				Some(Each)
					if Each.is_ascii_lowercase() || Each.is_ascii_digit() =>
				{
					true
				},

				Some(Each) if Each.is_ascii_uppercase() => {
					matches!(Next, Some(Following) if Following.is_ascii_lowercase())
				},

				_ => false,
			};

			if Boundary && !Out.is_empty() && !Out.ends_with('_') {
				Out.push('_');
			}

			Out.push(Character.to_ascii_lowercase());
		} else {
			Out.push(Character);
		}
	}

	Out
}

/// Normalize a `MainThreadLanguageFeaturesShape` register method
/// (`$registerCallHierarchyProvider`) to its snake-case kind token
/// (`call_hierarchy`).
fn Register_Token(Method: &str) -> String {
	let Core = Method.strip_prefix("$register").unwrap_or(Method);

	let Core = Core.strip_suffix("Provider").unwrap_or(Core);

	let Core = Core.strip_suffix("Support").unwrap_or(Core);

	Snake_Case(Core)
}

/// Validates one Pair row: Key is required.
pub fn Validate_Pair(Body: &Pair) -> Result<(), String> {
	if Body.Key.trim().is_empty() {
		return Err(String::from(
			"CodegenLanguageFeatureSurfacePair: Key is required",
		));
	}

	Ok(())
}

// Canonical CodegenLanguageFeatureSurfacePair Container kind (`Body = Pair`).
Carrier::Define_Container_Kind!(
	PairKind,
	"CodegenLanguageFeatureSurfacePair",
	Pair,
	Columns = ["Key", "Value"],
	Validate = Validate_Pair
);

/// Canonical Container row for one Pair.
pub type PairContainer = Carrier::Row<PairKind>;

impl Pair {
	/// Wraps this Pair row as one canonical Container row.
	pub fn As_Container(&self) -> PairContainer {
		PairContainer::From_Body(
			format!("CodegenLanguageFeatureSurfacePair:{}", self.Key),
			self.clone(),
		)
	}
}

// Canonical CodegenLanguageFeatureSurfaceLanguageFeatureSurfaceDerive Container
// kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	LanguageFeatureSurfaceDeriveKind,
	"CodegenLanguageFeatureSurfaceLanguageFeatureSurfaceDerive",
	LanguageFeatureSurfaceDerive,
	Columns = ["Variants", "Surfaces", "Provides", "Prepares", "Registrations"]
);

/// Canonical Container row for one LanguageFeatureSurfaceDerive.
pub type LanguageFeatureSurfaceDeriveContainer =
	Carrier::Row<LanguageFeatureSurfaceDeriveKind>;

impl LanguageFeatureSurfaceDerive {
	/// Wraps this LanguageFeatureSurfaceDerive row as one canonical Container
	/// row.
	pub fn As_Container(&self) -> LanguageFeatureSurfaceDeriveContainer {
		LanguageFeatureSurfaceDeriveContainer::From_Body(
			String::from(
				"CodegenLanguageFeatureSurfaceLanguageFeatureSurfaceDerive",
			),
			self.clone(),
		)
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::{Constants, Policy};

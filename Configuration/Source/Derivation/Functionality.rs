//! # Derivation::Functionality: FunctionalityRegistry rows, typed projections and Store::Derived publication
//!
//! ## Contract
//!
//! - `Rows() -> Result<Vec<Store::Derived::Row::DerivedRowType>, String>`
//!   validates `Maintain::Functionality::Catalog/Validate` and projects every
//!   canonical `Carrier::Functionality` row into one canonical
//!   `Kind::FunctionalityRegistry` derived row keyed by its `ID` (`NoticeID`):
//!   canonical Container slot columns (`NoticeID`, `Status`,
//!   `Origin.Generator`) through `DerivedRowType::From_Slots` plus the declared
//!   Body columns `ID`, `Name`, `Family`, `Plane`, `Owner`, `Primitive`,
//!   `Source`, `Generation`, `State`, `Capabilities`, `Weight`, `Evidence`,
//!   `Surface`; provenance
//!   `Maintain.Functionality@Land.FunctionalityRegistry/1`.
//! - `Publish(Store_Path) -> Result<usize, String>` / `Publish_Rows(Store_Path,
//!   Rows)` validate every row against the declared schema and publish through
//!   `Store::Derived::Publish::Fn` (empty clears the kind through
//!   `Replace::Fn`), so a repeat publish is write-if-changed and idempotent.
//! - `Domain` implements `Hosted::Derivation::Domain` id
//!   `Maintain.Functionality` version `functionality/1`: `Fingerprint` keys on
//!   the canonical row codec bytes (digest-keyed), `Derive` returns the typed
//!   `Output { Rows, Digest, Rust_Text, TS_Text }` through the typed binary
//!   codec (no JSON), `Artifacts` emits the generated Rust/TypeScript
//!   projections from the same rows (`Projection::Render_Rust` via `quote!` +
//!   `Hosted::Code::Pretty`, `Projection::Render_Ts` via the shared
//!   `Generator::Projection` emitter), and `Provenance` stamps the canonical
//!   `Land.Certificate/1` fields.
//! - `Functionality_From_Row` rebuilds one typed canonical `Functionality` from
//!   a published row, refusing another kind, a key disagreeing with ID, an
//!   unknown closed label and an out-of-range weight.
//!
//! ## Limits
//!
//! - Projection and publication only; catalog/validation/measurement stay in
//!   `Maintain::Functionality`, the row algebra in
//!   `Carrier::FunctionalityModel` and storage in `Store::Derived`.

/// Producer provenance stamped on every FunctionalityRegistry derived row.
pub const Provenance: &str =
	"Maintain.Functionality@Land.FunctionalityRegistry/1";

/// Stable derivation domain id.
pub const Domain_ID: &str = "Maintain.Functionality";

/// Derivation version; bump when rows or projections can change.
pub const Domain_Version: &str = "functionality/1";

/// Exact catalog command that regenerates the rows and projections.
pub const Regen_Command: &str = "cargo run -q -p Maintain -- Derivations Emit --Only Maintain.Functionality";

/// Generated Rust projection path relative to the Land root.
pub const Rust_Relative: &str =
	"Element/Maintain/Configuration/Generated/FunctionalityRegistry.rs";

/// Generated TypeScript projection path relative to the Land root.
pub const TS_Relative: &str =
	"Element/Maintain/Configuration/Generated/FunctionalityRegistry.ts";

/// Typed input of the Functionality derivation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {
	/// Land repository root.
	pub Root: PathBuf,
}

/// Typed output of the Functionality derivation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
	/// Canonical FunctionalityRegistry derived rows in ID order.
	pub Rows: Vec<Store::Derived::Row::DerivedRowType>,

	/// Canonical row digest of the encoded rows.
	pub Digest: String,

	/// Rendered generated Rust projection text.
	pub Rust_Text: String,

	/// Rendered generated TypeScript projection text.
	pub TS_Text: String,
}

impl Output {
	/// Build one output from canonical rows, digesting and rendering both
	/// projections.
	pub fn New(
		Rows: Vec<Store::Derived::Row::DerivedRowType>,
	) -> Result<Self, String> {
		let Digest = Rows_Digest(&Rows)?;

		let Rust_Text = Projection::Render_Rust(&Rows)?;

		let TS_Text = Projection::Render_Ts(&Rows)?;

		Ok(Output { Rows, Digest, Rust_Text, TS_Text })
	}
}

/// The Functionality derivation domain registered with `Hosted::Derivation`.
pub struct Domain;

impl Hosted::Derivation::Domain for Domain {
	type Input = Input;

	type Output = Output;

	const ID: &'static str = Domain_ID;

	const VERSION: &'static str = Domain_Version;

	fn Fingerprint(
		_Input: &Self::Input,
	) -> Result<Hosted::Derivation::Fingerprint, Hosted::Derivation::Error>
	{
		let Rows = Rows()
			.map_err(|Why| Hosted::Derivation::Error::Fn(Self::ID, Why))?;

		let mut Fp = Hosted::Derivation::Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Self::VERSION);

		for Row in &Rows {
			let Encoded = Store::Derived::Codec::Encode(Row)
				.map_err(|Why| Hosted::Derivation::Error::Fn(Self::ID, Why))?;

			Fp.Text(Row.Key.as_str());

			Fp.Bytes(&Encoded);
		}

		Ok(Fp)
	}

	fn Derive(
		_Input: &Self::Input,

		_Context: &Hosted::Derivation::Context<'_>,
	) -> Result<Self::Output, Hosted::Derivation::Error> {
		let Rows = Rows()
			.map_err(|Why| Hosted::Derivation::Error::Fn(Self::ID, Why))?;

		Output::New(Rows)
			.map_err(|Why| Hosted::Derivation::Error::Fn(Self::ID, Why))
	}

	fn Provenance(
		_Input: &Self::Input,

		Output: &Self::Output,

		Certificate: &mut Hosted::Derivation::Certificate,
	) {
		Certificate.Generator = String::from("Maintain Functionality");

		Certificate.Regen = Regen_Command.to_string();

		Certificate.Policy = String::from("Mixed");

		Certificate
			.Metadata
			.insert(String::from("Rows"), serde_json::json!(Output.Rows.len()));

		Certificate
			.Metadata
			.insert(String::from("Digest"), serde_json::json!(Output.Digest));
	}

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		let mut Out = Vec::new();

		Store::Foundation::Codec::Put_Count(
			&mut Out,
			Output.Rows.len(),
			"functionality-registry",
		)
		.ok()?;

		for Row in &Output.Rows {
			let Encoded = Store::Derived::Codec::Encode(Row).ok()?;

			Store::Foundation::Codec::Put_Count(
				&mut Out,
				Encoded.len(),
				"functionality-registry",
			)
			.ok()?;

			Out.extend_from_slice(&Encoded);
		}

		Some(Out)
	}

	fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
		let mut Cursor = Store::Foundation::Codec::Cursor::New(
			Bytes,
			"functionality-registry",
		);

		let Count = Cursor.Count().ok()?;

		let mut Rows = Vec::with_capacity(Count.min(1024));

		for _ in 0..Count {
			let Slice = Cursor.Slice().ok()?;

			Rows.push(Store::Derived::Codec::Decode(Slice).ok()?);
		}

		if Cursor.Remaining() != 0 {
			return None;
		}

		Output::New(Rows).ok()
	}

	fn Artifacts(
		_Input: &Self::Input,

		Output: &Self::Output,
	) -> Vec<Hosted::Derivation::Artifact> {
		vec![
			Hosted::Derivation::Artifact::New(
				Rust_Relative,
				Output.Rust_Text.clone(),
			),
			Hosted::Derivation::Artifact::New(
				TS_Relative,
				Output.TS_Text.clone(),
			),
		]
	}
}

/// Builds the canonical `FunctionalityRegistry` Derived rows.
pub fn Rows() -> Result<Vec<Store::Derived::Row::DerivedRowType>, String> {
	let Catalog = crate::Functionality::Catalog()?;

	crate::Functionality::Validate()?;

	Ok(Catalog.Rows().into_iter().map(Row_Of).collect())
}

/// Projects one canonical Functionality row into its canonical
/// FunctionalityRegistry derived row.
pub fn Row_Of(Row: &Functionality) -> Store::Derived::Row::DerivedRowType {
	let Body = &Row.Body;

	let Capabilities: Vec<String> = Body
		.Capabilities
		.iter()
		.map(|Each| Each.As_Str().to_string())
		.collect();

	Store::Derived::Row::DerivedRowType::From_Slots(
		Store::Derived::Kind::DerivedKindEnum::FunctionalityRegistry,
		Body.ID.clone(),
		vec![
			Text("ID", &Body.ID),
			Text("Name", &Body.Name),
			Text("Family", Body.Family.As_Str()),
			Text("Plane", Body.Plane.As_Str()),
			Text("Owner", &Body.Owner),
			Text("Primitive", Body.Primitive.As_Str()),
			Text("Source", &Body.Source),
			Text("Generation", Body.Generation.As_Str()),
			Text("State", Body.State.As_Str()),
			List("Capabilities", &Capabilities),
			Unsigned("Weight", Body.Weight as usize),
			Text("Evidence", &Body.Evidence),
			Text("Surface", &Body.Surface),
		],
		Provenance.to_string(),
		String::new(),
	)
}

/// Rebuilds one canonical Functionality row from a FunctionalityRegistry
/// derived row.
pub fn Functionality_From_Row(
	Row: &Store::Derived::Row::DerivedRowType,
) -> Result<Functionality, String> {
	if Row.Kind != Store::Derived::Kind::DerivedKindEnum::FunctionalityRegistry
	{
		return Err(format!(
			"functionality-registry: derived row `{}` belongs to kind `{}`",
			Row.Key,
			Row.Kind.Name()
		));
	}

	let ID = Row.Column_Text("ID");

	if ID.is_empty() {
		return Err(format!(
			"functionality-registry: derived row `{}` has no ID",
			Row.Key
		));
	}

	if ID != Row.Key {
		return Err(format!(
			"functionality-registry: derived row key `{}` disagrees with ID `{ID}`",
			Row.Key
		));
	}

	let Parsed = |Label: &str, Name: &str| -> Result<String, String> {
		if Label.trim().is_empty() {
			return Err(format!(
				"functionality-registry: derived row `{}` has no {Name}",
				Row.Key
			));
		}

		Ok(Label.to_string())
	};

	let Family_Text = Parsed(&Row.Column_Text("Family"), "Family")?;

	let Family = FunctionalityFamily::Enum::From_Str(&Family_Text)
		.ok_or_else(|| format!("functionality-registry: derived row `{}` has unknown Family `{Family_Text}`", Row.Key))?;

	let Plane_Text = Parsed(&Row.Column_Text("Plane"), "Plane")?;

	let Plane =
		FunctionalityPlane::Enum::From_Str(&Plane_Text).ok_or_else(|| {
			format!(
				"functionality-registry: derived row `{}` has unknown Plane `{Plane_Text}`",
				Row.Key
			)
		})?;

	let Primitive_Text = Parsed(&Row.Column_Text("Primitive"), "Primitive")?;

	let Primitive = FunctionalityPrimitive::Enum::From_Str(&Primitive_Text)
		.ok_or_else(|| format!("functionality-registry: derived row `{}` has unknown Primitive `{Primitive_Text}`", Row.Key))?;

	let Generation_Text = Parsed(&Row.Column_Text("Generation"), "Generation")?;

	let Generation = FunctionalityGeneration::Enum::From_Str(&Generation_Text)
		.ok_or_else(|| format!("functionality-registry: derived row `{}` has unknown Generation `{Generation_Text}`", Row.Key))?;

	let State_Text = Parsed(&Row.Column_Text("State"), "State")?;

	let State = NoticeStatus::Enum::From_Str(&State_Text).ok_or_else(|| {
		format!(
			"functionality-registry: derived row `{}` has unknown State `{State_Text}`",
			Row.Key
		)
	})?;

	let mut Capabilities: Vec<Capability::Enum> = Vec::new();

	for Each in Row.Column_List("Capabilities") {
		let Capability_Value =
			Capability::Enum::From_Str(&Each).ok_or_else(|| {
				format!(
					"functionality-registry: derived row `{}` has unknown Capability `{Each}`",
					Row.Key
				)
			})?;

		Capabilities.push(Capability_Value);
	}

	let Weight =
		u32::try_from(Row.Column_Unsigned("Weight")).map_err(|_| {
			format!(
				"functionality-registry: derived row `{}` Weight exceeds u32",
				Row.Key
			)
		})?;

	let Body = FunctionalityFields::Struct {
		ID: ID.clone(),

		Name: Row.Column_Text("Name"),

		Family,

		Plane,

		Owner: Row.Column_Text("Owner"),

		Primitive,

		Source: Row.Column_Text("Source"),

		Generation,

		State,

		Capabilities,

		Weight,

		Evidence: Row.Column_Text("Evidence"),

		Surface: Row.Column_Text("Surface"),
	};

	let Functionality = Functionality::From_Body(ID, Body);

	Functionality.Validate()?;

	Ok(Functionality)
}

/// Canonical row digest over the encoded rows.
pub fn Rows_Digest(
	Rows: &[Store::Derived::Row::DerivedRowType],
) -> Result<String, String> {
	let mut Hasher = Hosted::Digest::Rows::Builder::New();

	for Row in Rows {
		let Encoded = Store::Derived::Codec::Encode(Row)?;

		Hasher.Row(Row.Key.as_str(), &Encoded);
	}

	Ok(Hasher.Finish())
}

/// Publishes the canonical `FunctionalityRegistry` rows through
/// `Store::Derived::Publish::Fn`.
pub fn Publish(Store_Path: &Path) -> Result<usize, String> {
	let Rows = Rows()?;

	Publish_Rows(Store_Path, &Rows)
}

/// Publishes explicit canonical FunctionalityRegistry rows; an empty set clears
/// the kind.
pub fn Publish_Rows(
	Store_Path: &Path,

	Rows: &[Store::Derived::Row::DerivedRowType],
) -> Result<usize, String> {
	for Row in Rows {
		if Row.Kind
			!= Store::Derived::Kind::DerivedKindEnum::FunctionalityRegistry
		{
			return Err(format!(
				"functionality-registry: row `{}` belongs to kind `{}`",
				Row.Key,
				Row.Kind.Name()
			));
		}

		Store::Derived::Schema::Validate::Fn(Row)?;

		Row.Validate()?;
	}

	if Rows.is_empty() {
		Store::Derived::Replace::Fn(
			Store_Path,
			Store::Derived::Kind::DerivedKindEnum::FunctionalityRegistry,
			&[],
		)
	} else {
		Store::Derived::Publish::Fn(Store_Path, Rows)
	}
}

pub mod Projection;

fn Column(
	Name: &str,

	Value: Store::Derived::Value::DerivedValueEnum,
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn { Name: Name.to_string(), Value }
}

fn Text(Name: &str, Value: &str) -> Store::Derived::Column::DerivedColumn {
	Column(
		Name,
		Store::Derived::Value::DerivedValueEnum::Text(Value.to_string()),
	)
}

fn Unsigned(Name: &str, Value: usize) -> Store::Derived::Column::DerivedColumn {
	Column(
		Name,
		Store::Derived::Value::DerivedValueEnum::Unsigned(Value as u64),
	)
}

fn List(
	Name: &str,

	Values: &[String],
) -> Store::Derived::Column::DerivedColumn {
	Column(
		Name,
		Store::Derived::Value::DerivedValueEnum::TextList(Values.to_vec()),
	)
}

use std::path::{Path, PathBuf};

use ::Common::Notice::{
	Capability,
	Functionality,
	FunctionalityFamily,
	FunctionalityFields,
	FunctionalityGeneration,
	FunctionalityPlane,
	FunctionalityPrimitive,
	NoticeStatus,
};

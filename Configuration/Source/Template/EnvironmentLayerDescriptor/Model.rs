//! # Template::EnvironmentLayerDescriptor::Model: the typed env-layer and inventory-layout rows
//!
//! ## Contract
//!
//! - `Chunk`: one ordered piece of a layered environment file: a raw `Text`
//!   prose/comment block or one `Entry { Key, Value, Active }` assignment;
//!   `Active=false` renders the assignment commented out.
//! - `Sample`: the `.Sample` fallback relation of a layer: `Same`
//!   (byte-identical to the dev file), `Own` (its own authored chunk list) or
//!   `Absent` (no `.Sample` file).
//! - `Layer`: one `.env.Land*` file: its relative `File` name, ordered `Chunks`
//!   and `Sample` relation.
//! - `Inventory_Layer`: the land-config inventory layer order and JSDoc comment
//!   block; the rows rendered under a layer are
//!   `Hosted::Environment::Vocabulary::External_Rows()` rows whose `Layer`
//!   equals `Name`.
//!
//! ## Limits
//!
//! - Layout and env-layer rows only; vocabulary rows live in
//!   `Hosted::Environment::Vocabulary` and rendering, validation and projection
//!   stay in the sibling modules.

/// One ordered piece of a layered environment file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chunk {
	/// A raw prose/comment block without a trailing newline.
	Text(&'static str),

	/// One `Key=Value` assignment; `Active=false` renders it commented out.
	Entry { Key: &'static str, Value: &'static str, Active: bool },
}

/// The `.Sample` fallback relation of one layered environment file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sample {
	/// The `.Sample` file is byte-identical to the dev file.
	Same,

	/// The `.Sample` file has its own authored chunk list.
	Own(&'static [Chunk]),

	/// No `.Sample` file is projected for this layer.
	Absent,
}

/// One layered `.env.Land*` file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layer {
	/// The root-relative file name, such as `.env.Land`.
	pub File: &'static str,

	/// The ordered chunks of the dev file.
	pub Chunks: &'static [Chunk],

	/// The `.Sample` fallback relation.
	pub Sample: Sample,
}

/// One land-config inventory layer with its prose comment block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Inventory_Layer {
	/// The layer key in land-config.json.
	pub Name: &'static str,

	/// The raw JSDoc comment block that precedes the layer key.
	pub Comment: &'static str,
}

/// Validates one Layer row: File is required.
pub fn Validate_Layer(Body: &Layer) -> Result<(), String> {
	if Body.File.trim().is_empty() {
		return Err(String::from("ConfigurationLayer: File is required"));
	}

	Ok(())
}

// Canonical ConfigurationLayer Container kind (`Body = Layer`).
Common::Define_Notice_Kind!(
	LayerKind,
	"ConfigurationLayer",
	Layer,
	Columns = ["File", "Chunks", "Sample"],
	Validate = Validate_Layer
);

/// Canonical Container row for one Layer.
pub type LayerContainer = Common::Notice::Row<LayerKind>;

impl Layer {
	/// Wraps this Layer row as one canonical Container row.
	pub fn As_Container(&self) -> LayerContainer {
		LayerContainer::From_Body(
			format!("ConfigurationLayer:{}", self.File),
			self.clone(),
		)
	}
}

/// Validates one Inventory_Layer row: Name is required.
pub fn Validate_Inventory_Layer(Body: &Inventory_Layer) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"ConfigurationInventory_Layer: Name is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationInventory_Layer Container kind (`Body =
// Inventory_Layer`).
Common::Define_Notice_Kind!(
	Inventory_LayerKind,
	"ConfigurationInventory_Layer",
	Inventory_Layer,
	Columns = ["Name", "Comment"],
	Validate = Validate_Inventory_Layer
);

/// Canonical Container row for one Inventory_Layer.
pub type Inventory_LayerContainer = Common::Notice::Row<Inventory_LayerKind>;

impl Inventory_Layer {
	/// Wraps this Inventory_Layer row as one canonical Container row.
	pub fn As_Container(&self) -> Inventory_LayerContainer {
		Inventory_LayerContainer::From_Body(
			format!("ConfigurationInventory_Layer:{}", self.Name),
			self.clone(),
		)
	}
}

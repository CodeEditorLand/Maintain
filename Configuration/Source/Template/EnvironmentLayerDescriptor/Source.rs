//! # Template::EnvironmentLayerDescriptor::Source: the one authored env-layer layout, route-alias and inventory-layout descriptor
//!
//! ## Contract
//!
//! - `Layers::Table::Fn() -> &'static [Layer]`: every layered `.env.Land*` file in
//!   projection order, each with its ordered `Chunk` rows and its `.Sample`
//!   fallback relation (`Same`, `Own` or `Absent`); every key/value pair is a
//!   typed `Entry` row and every prose block is a `Text` row, so one authored
//!   table owns every env-layer key and every file layout.
//! - `Inventory::Fn() -> &'static [Inventory_Layer]`: the land-config inventory
//!   layer order and JSDoc comment blocks; the rows themselves live in the one
//!   vocabulary owner `Hosted::Environment::Vocabulary::External_Rows()` and
//!   are rendered under their `Layer`.
//! - `Profile_Aliases::Fn() -> &'static [(&'static str, &'static str)]`: the
//!   route/profile alias rows (`d`, `de`, `dm`, `p`, `r`, `w`) the CLI alias
//!   resolver reads.
//! - `Environment_Prefixes::Fn() -> &'static [(&'static str, &'static str)]`: the
//!   per-crate environment-variable prefix rows.
//! - `MUST` stay the only authored copy of every `.env.Land*` key/value,
//!   inventory layer layout and route alias; `Render`, `Digest`, `Validate` and
//!   `Project` derive every byte from it and from
//!   `Hosted::Environment::Vocabulary`.
//!
//! ## Limits
//!
//! - Owns layout and env-layer rows only; the vocabulary of inventory and
//!   derived keys stays in `Hosted::Environment::Vocabulary` and
//!   rendering/projection stay in the sibling modules.
//!
//! Schema index: `Source` declares the layer, inventory-layout and alias
//! tables.


pub mod Environment_Prefixes;

pub mod Inventory;

pub mod Layers;

pub mod Profile_Aliases;

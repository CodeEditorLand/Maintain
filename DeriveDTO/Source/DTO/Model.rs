//! # DeriveDTO::DTO::Model: the DTO model records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Family_Model`, `Field_Model`, `Item_Kind`,
//!   `Item_Model`, `Mountain_Item`, `Project`, `Ts_Shape`, `Variant_Model`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Model/Family_Model.rs"]
pub mod Family_Model;

#[path = "Model/Field_Model.rs"]
pub mod Field_Model;

#[path = "Model/Item_Kind.rs"]
pub mod Item_Kind;

#[path = "Model/Item_Model.rs"]
pub mod Item_Model;

#[path = "Model/Mountain_Item.rs"]
pub mod Mountain_Item;

#[path = "Model/Project.rs"]
pub mod Project;

#[path = "Model/Ts_Shape.rs"]
pub mod Ts_Shape;

#[path = "Model/Variant_Model.rs"]
pub mod Variant_Model;

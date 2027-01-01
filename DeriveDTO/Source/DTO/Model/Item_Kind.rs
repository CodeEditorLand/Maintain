//! # DeriveDTO::DTO::Model::Item_Kind: The declaration class of one DTO item.
//!
//! ## Contract
//!
//! - `ModelItem_Kind`: The declaration class of one DTO item.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Model`; the parent module owns the shared
//!   contract.

/// The declaration class of one DTO item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelItem_Kind {

	/// A struct or transparent wrapper.
	Struct,

	/// An enum.
	Enum,
}

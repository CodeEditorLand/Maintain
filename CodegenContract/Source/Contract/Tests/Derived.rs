//! # Contract::Tests::Derived: typed cross-language-row tests
//!
//! ## Contract
//!
//! - `Rows_Publish_Typed_CrossLanguage_Rows` proves `Derived::Rows` and
//!   `Derived::Publish_To` publish one typed `CrossLanguage` row per authored
//!   type with the DTO provenance and schema digest, and `Store::Derived::Read`
//!   reads the same row count back.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Rows_Publish_Typed_CrossLanguage_Rows;

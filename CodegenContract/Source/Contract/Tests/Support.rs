//! # Contract::Tests::Support: shared contract-test fixtures
//!
//! ## Contract
//!
//! - `Sample_Output` builds the sample `Output` over `Facts::Types()` with the
//!   canonical `Render` artifact paths; `Temp_Root` creates one scratch
//!   directory; `Primitive` builds a primitive type expression; `Pin_Kind`
//!   builds one pin row; `Sample_Types` builds the four-type sample schema;
//!   `Upstream_Sample`, `Mountain_Sample` and `Storage_Sample` hold the
//!   authoritative pin source texts.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Mountain_Sample;

pub mod Pin_Kind;

pub mod Primitive;

pub mod Sample_Output;

pub mod Sample_Types;

pub mod Storage_Sample;

pub mod Temp_Root;

pub mod Upstream_Sample;

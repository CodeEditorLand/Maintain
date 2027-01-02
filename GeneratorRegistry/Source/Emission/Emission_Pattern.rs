//! # GeneratorRegistry::Emission::Emission_Pattern: source-path pattern kind of an emission exemption or baseline row
//!
//! ## Contract
//!
//! - `Enum`: source-path pattern kind of an emission exemption or baseline row.
//!
//! ## Limits
//!
//! - One shape leaf of `GeneratorRegistry::Emission`; the parent barrel owns the shared contract.
//!
//! Schema index: this file declares its children and owns `Enum`.

pub mod From_Label;

pub mod Label;

/// One manual emission pattern checked by the generation emission gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	Fmt,

	PushStr,

	Replace,

	Find,

	Write,

	Template,
}

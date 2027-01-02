//! # GeneratorRegistry::Emission::Emission_Kind: emission category of an emission exemption row
//!
//! ## Contract
//!
//! - `Enum`: emission category of an emission exemption row.
//!
//! ## Limits
//!
//! - One shape leaf of `GeneratorRegistry::Emission`; the parent barrel owns the shared contract.
//!
//! Schema index: this file declares its children and owns `Enum`.

pub mod From_Label;

pub mod Label;

/// Why one emission pattern occurrence is exempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	RefusalText,

	Path,

	RowLookup,

	Report,

	Config,

	Doc,

	Test,

	ShellTemplate,

	PrinterInternals,
}

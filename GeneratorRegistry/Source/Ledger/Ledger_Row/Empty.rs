//! # GeneratorRegistry::Ledger::Ledger_Row::Empty: placeholder ledger projection for generator-section derivation rows
//!
//! ## Contract
//!
//! - `Const`: the empty `Ledger_Row` placeholder used when a generator row has no
//!   committed ledger projection.
//!
//! ## Limits
//!
//! - Crate-internal placeholder; `Generator_Ledger::Fn` replaces it.

/// Placeholder ledger projection for `Section::Generators` derivation rows;
/// `Derivations()` replaces it with the projection of the authored
/// `Generators()` row.
pub(crate) const Const: Struct = Struct {
	ID: "",

	Domain: "",

	Producer: "",

	Source: "",

	Version: "",

	Schema: "",

	Certificate: "",

	Certificate_Policy: "",

	Inputs: &[],

	Outputs: &[],

	Regen: "",

	Policy: "",

	Gate: "",

	Renderers: &[],

	Mechanism: Mechanism::Config,

	Language: Language::Other,
};

use super::Struct;
use crate::Generator::Language::Enum as Language;
use crate::Generator::Mechanism::Enum as Mechanism;

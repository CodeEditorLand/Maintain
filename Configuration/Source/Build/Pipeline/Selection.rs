//! # Build::Pipeline::Selection: the one CLI selection table (Build and
//! Regenerate) with label words and selected DAG stages
//!
//! ## Contract
//!
//! - `Enum`: one CLI surface over the shared stage DAG, generated from the
//!   local `Define_Pipeline_Selections` macro rows.
//! - The macro generates `ALL`, `All`, `Label` and `Stages` from the same
//!   authored selection rows; the rows stay byte-identical in this leaf.
//! - Selection rows declare `Build` and `Regenerate` in deterministic order
//!   with their selected semantic stages.
//!
//! ## Limits
//!
//! - Macro definition and invocation stay in one leaf so the selection table
//!   has one owner; no `pub use` re-exports.

/// Declares the one CLI selection table: enum variants in deterministic order
/// plus, per selection, its pipeline label word and selected DAG stages.
/// `ALL`, `All`, `Label` and `Stages` are generated from the same rows.
macro_rules! Define_Pipeline_Selections {
	($(
		$(#[$Meta:meta])*
		$Variant:ident => {
			Label: $Label:expr,
			Stages: [$($Node:ident),+ $(,)?],
		}
	),+ $(,)?
) => {
		/// One CLI surface over the shared stage DAG.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub enum Enum {
			$(
				$(#[$Meta])*
				$Variant
			),+
		}

		impl Enum {
			/// Every selection in deterministic order.
			pub const ALL: &'static [Self] = &[$(Self::$Variant),+];

			/// Every selection in deterministic order.
			pub const fn All() -> &'static [Self] { Self::ALL }

			/// The pipeline word used in gate refusal messages.
			pub const fn Label(self) -> &'static str {
				match self {
					$(Self::$Variant => $Label),+
				}
			}

			/// The selected semantic stages in declaration order.
			pub const fn Stages(self) -> &'static [Stage] {
				match self {
					$(Self::$Variant => &[$(Stage::$Node),+]),+
				}
			}
		}
	};
}

/// The one CLI selection declaration: each pipeline surface carries its label
/// word and its selected semantic stages.
Define_Pipeline_Selections!(
	/// The normal build's derive/gate stage subset.
	Build => {
		Label: "build",
		Stages: [
			OrderCheck,
			Facts,
			Codegen,
			Derivations,
			StateAuthorityPublish,
			RegistryProjectionPublish,
			Gate,
		],
	},
	/// The post-hold regeneration pipeline's stage subset.
	Regenerate => {
		Label: "regenerate",
		Stages: [
			RestInspectFact,
			OrderCheck,
			Facts,
			Codegen,
			Derivations,
			StateAuthorityPublish,
			StoreCompact,
			Gate,
			Manual,
		],
	},
);

use crate::Build::Pipeline::{
	Stage::Enum as Stage,
};

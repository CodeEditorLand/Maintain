//! # Fixture::Environment::Poison::Table::Poisons: the poison table: semantic poisons must be detected, cosmetic poisons must leave the extracted fact rows unchanged
//!
//! ## Contract
//!
//! - `Fn`: the poison table: semantic poisons must be detected, cosmetic
//!   poisons must leave the extracted fact rows unchanged.
//!
//! ## Limits
//!
//! - One leaf of `Fixture::Environment::Poison::Table`; the parent module owns
//!   the shared contract.

/// The poison table: semantic poisons must be detected, cosmetic poisons must
/// leave the extracted fact rows unchanged.
pub fn Fn() -> &'static [crate::Environment::Poison::Table::Poison::TablePoison]
{
	&[
		crate::Environment::Poison::Table::Poison::TablePoison {
			Name: "tamper-store-row",

			Kind: "semantic",

			Expect: "detected",

			Apply: Poison_Tamper_Row::Fn,
		},
		crate::Environment::Poison::Table::Poison::TablePoison {
			Name: "empty-channel-id",

			Kind: "semantic",

			Expect: "refused",

			Apply: Poison_Empty_Channel_ID::Fn,
		},
		crate::Environment::Poison::Table::Poison::TablePoison {
			Name: "digest-mismatch",

			Kind: "semantic",

			Expect: "detected",

			Apply: Poison_Digest_Mismatch::Fn,
		},
		crate::Environment::Poison::Table::Poison::TablePoison {
			Name: "missing-module",

			Kind: "semantic",

			Expect: "detected",

			Apply: Poison_Missing_Module::Fn,
		},
		crate::Environment::Poison::Table::Poison::TablePoison {
			Name: "line-past-end",

			Kind: "semantic",

			Expect: "detected",

			Apply: Poison_Line_Past_End::Fn,
		},
		crate::Environment::Poison::Table::Poison::TablePoison {
			Name: "test-path-row",

			Kind: "semantic",

			Expect: "detected",

			Apply: Poison_Test_Path::Fn,
		},
		crate::Environment::Poison::Table::Poison::TablePoison {
			Name: "duplicate-row",

			Kind: "semantic",

			Expect: "refused",

			Apply: Poison_Duplicate_Row::Fn,
		},
		crate::Environment::Poison::Table::Poison::TablePoison {
			Name: "truncated-store",

			Kind: "semantic",

			Expect: "detected",

			Apply: Poison_Truncated_Store::Fn,
		},
		crate::Environment::Poison::Table::Poison::TablePoison {
			Name: "append-comment",

			Kind: "cosmetic",

			Expect: "unchanged",

			Apply: Poison_Append_Comment::Fn,
		},
		crate::Environment::Poison::Table::Poison::TablePoison {
			Name: "append-whitespace",

			Kind: "cosmetic",

			Expect: "unchanged",

			Apply: Poison_Append_Whitespace::Fn,
		},
	]
}

use crate::Environment::Poison::{
	Apply::{
		Poison_Append_Comment,
		Poison_Append_Whitespace,
		Poison_Digest_Mismatch,
		Poison_Duplicate_Row,
	},
	Detect::{
		Poison_Empty_Channel_ID,
		Poison_Line_Past_End,
		Poison_Missing_Module,
		Poison_Tamper_Row,
	},
	Table::{Poison_Test_Path, Poison_Truncated_Store},
};

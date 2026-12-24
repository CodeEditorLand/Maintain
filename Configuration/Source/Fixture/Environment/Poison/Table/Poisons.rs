//! # Fixture::Environment::Poison::Table::Poisons: The poison table: semantic poisons must be detected, cosmetic poisons must
//!
//! ## Contract
//!
//! - `Fn`: The poison table: semantic poisons must be detected, cosmetic poisons must
//!
//! ## Limits
//!
//! - One leaf of `Fixture::Environment::Poison::Table`; the parent module owns the shared contract.

/// The poison table: semantic poisons must be detected, cosmetic poisons must
/// leave the extracted fact rows unchanged.
pub fn Fn() -> &'static [crate::Fixture::Environment::Poison::Table::Poison::Struct] {
	&[
		crate::Fixture::Environment::Poison::Table::Poison::Struct {
			Name:"tamper-store-row",

			Kind:"semantic",

			Expect:"detected",

			Apply:Poison_Tamper_Row::Fn,
		},
		crate::Fixture::Environment::Poison::Table::Poison::Struct {
			Name:"empty-channel-id",

			Kind:"semantic",

			Expect:"refused",

			Apply:Poison_Empty_Channel_ID::Fn,
		},
		crate::Fixture::Environment::Poison::Table::Poison::Struct {
			Name:"digest-mismatch",

			Kind:"semantic",

			Expect:"detected",

			Apply:Poison_Digest_Mismatch::Fn,
		},
		crate::Fixture::Environment::Poison::Table::Poison::Struct {
			Name:"missing-module",

			Kind:"semantic",

			Expect:"detected",

			Apply:Poison_Missing_Module::Fn,
		},
		crate::Fixture::Environment::Poison::Table::Poison::Struct {
			Name:"line-past-end",

			Kind:"semantic",

			Expect:"detected",

			Apply:Poison_Line_Past_End::Fn,
		},
		crate::Fixture::Environment::Poison::Table::Poison::Struct {
			Name:"test-path-row",

			Kind:"semantic",

			Expect:"detected",

			Apply:Poison_Test_Path::Fn,
		},
		crate::Fixture::Environment::Poison::Table::Poison::Struct {
			Name:"duplicate-row",

			Kind:"semantic",

			Expect:"refused",

			Apply:Poison_Duplicate_Row::Fn,
		},
		crate::Fixture::Environment::Poison::Table::Poison::Struct {
			Name:"truncated-store",

			Kind:"semantic",

			Expect:"detected",

			Apply:Poison_Truncated_Store::Fn,
		},
		crate::Fixture::Environment::Poison::Table::Poison::Struct {
			Name:"append-comment",

			Kind:"cosmetic",

			Expect:"unchanged",

			Apply:Poison_Append_Comment::Fn,
		},
		crate::Fixture::Environment::Poison::Table::Poison::Struct {
			Name:"append-whitespace",

			Kind:"cosmetic",

			Expect:"unchanged",

			Apply:Poison_Append_Whitespace::Fn,
		},
	]
}

use crate::Fixture::Environment::Poison::Apply::{
	Poison_Append_Comment, Poison_Append_Whitespace, Poison_Digest_Mismatch, Poison_Duplicate_Row,
};
use crate::Fixture::Environment::Poison::Detect::{
	Poison_Empty_Channel_ID, Poison_Line_Past_End, Poison_Missing_Module, Poison_Tamper_Row,
};
use crate::Fixture::Environment::Poison::Table::{
	Poison_Test_Path, Poison_Truncated_Store,
};

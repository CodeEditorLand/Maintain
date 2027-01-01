//! # Ownership::Size::Allowance: authored relative explanations for intentional growth
//!
//! ## Contract
//!
//! - `Allowance`: one explicit explanation row `{ Category, ID,
//!   Maximum_Basis_Points, Reason, Expires }`; `Maximum_Basis_Points` is the
//!   relative ceiling above the accepted baseline the explanation covers.
//! - `Allowances`: the authored typed table; empty until an intentional growth
//!   needs an explanation. Never add a row to hide an unexplained regression.
//! - `Find`: typed lookup by `(Category, ID)`.
//! - `Is_Usable`: whether the row has a non-empty reason, a valid `YYYY-MM-DD`
//!   expiry that has not passed relative to `Today`, and a ceiling at least the
//!   category tolerance.
//! - `Validate`: reports duplicate, missing-reason, invalid-expiry, expired and
//!   below-tolerance rows; never stops at the first problem.
//! - `MUST` every row be justified and time-boxed; unexplained allowances are
//!   not allowed.
//!
//! ## Limits
//!
//! - Authored typed policy, not a generated artifact and not a JSON baseline;
//!   the measured artifact inventory stays in `Collect` and the ratchet bytes
//!   in `Baseline`.

/// One authored relative explanation for intentional size growth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Allowance {

	/// Tracked category the explanation applies to.
	pub Category:super::Model::Category,

	/// Stable entry identity (producer id or path-derived id).
	pub ID:&'static str,

	/// Maximum allowed relative growth above the accepted baseline, in basis
	/// points (10_000 = 100% growth).
	pub Maximum_Basis_Points:u32,

	/// Explicit human reason the growth is expected and accepted.
	pub Reason:&'static str,

	/// Expiry calendar date (`YYYY-MM-DD`, UTC); an expired explanation fails.
	pub Expires:&'static str,
}

/// Authored explanations; add rows only with a real reason and a future expiry.
pub static Allowances:&[Allowance] = &[];

/// Find the explanation row for one `(Category, ID)`.
pub fn Find<'a>(
	Rows:&'a [Allowance],

	Category:super::Model::Category,

	ID:&str,
) -> Option<&'a Allowance> {

	Rows.iter().find(|Each| Each.Category == Category && Each.ID == ID)
}

/// Whether one allowance row is justified, unexpired and at least the category
/// tolerance.
pub fn Is_Usable(Allowance:&Allowance, Today:&str) -> bool {

	!Allowance.Reason.trim().is_empty()

		&& Is_ISO_Date(Allowance.Expires)

		&& !Is_Expired(Allowance.Expires, Today)

		&& Allowance.Maximum_Basis_Points
			>= Allowance.Category.Tolerance_Basis_Points()
}

/// Validate every authored allowance row against `Today`.
pub fn Validate(Rows:&[Allowance], Today:&str) -> Vec<super::Model::Finding> {

	let mut Out:Vec<super::Model::Finding> = Vec::new();

	let mut Seen:BBTreeSet<(super::Model::Category, &str)> = BBTreeSet::new();

	for Each in Rows {
		if Each.ID.trim().is_empty() {
			Out.push(super::Model::Finding::New(
				"SizeAllowanceInvalid",

				Each.Category,

				Each.ID,

				String::from("allowance row has an empty ID"),
			));
		}

		if !Seen.insert((Each.Category, Each.ID)) {
			Out.push(super::Model::Finding::New(
				"SizeAllowanceDuplicate",

				Each.Category,

				Each.ID,

				format!(
					"duplicate allowance row for `{}` `{}`",

					Each.Category.Label(),

					Each.ID
				),
			));
		}

		if Each.Reason.trim().is_empty() {
			Out.push(super::Model::Finding::New(
				"SizeAllowanceMissingReason",

				Each.Category,

				Each.ID,

				format!(
					"allowance for `{}` `{}` has no explicit Reason; unexplained allowances are not allowed",

					Each.Category.Label(),

					Each.ID
				),
			));
		}

		if !Is_ISO_Date(Each.Expires) {
			Out.push(super::Model::Finding::New(
				"SizeAllowanceInvalidExpiry",

				Each.Category,

				Each.ID,

				format!(
					"allowance for `{}` `{}` has no valid Expires (YYYY-MM-DD); unexplained allowances are not allowed",

					Each.Category.Label(),

					Each.ID
				),
			));
		} else if Is_Expired(Each.Expires, Today) {
			Out.push(super::Model::Finding::New(
				"SizeAllowanceExpired",

				Each.Category,

				Each.ID,

				format!(
					"allowance for `{}` `{}` expired on {} (today {Today}); renew with an explicit reason or reduce the artifact",

					Each.Category.Label(),

					Each.ID,

					Each.Expires
				),
			));
		}

		if Each.Maximum_Basis_Points < Each.Category.Tolerance_Basis_Points() {
			Out.push(super::Model::Finding::New(
				"SizeAllowanceBelowTolerance",

				Each.Category,

				Each.ID,

				format!(
					"allowance for `{}` `{}` maximum {} bp is below the category tolerance {} bp",

					Each.Category.Label(),

					Each.ID,

					Each.Maximum_Basis_Points,

					Each.Category.Tolerance_Basis_Points()
				),
			));
		}
	}

	Out
}

use bbtree::unsync::BBTreeSet;

use crate::Validate::Check::Silent_Failure::{Is_Expired, Is_ISO_Date};

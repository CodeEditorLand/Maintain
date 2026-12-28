//! # Codegen::Generator::SwallowRules::MountainException: justified Mountain differences from Common's swallow policy
//!
//! ## Contract
//!
//! - `Enum`: one typed Mountain exception to the `Common::Route::Swallow`
//!   projection: `Omit { Pattern, Reason }` drops a row the Mountain shim must
//!   pass through, and `Redirect { Pattern, Target, Reason }` sends a row to a
//!   Mountain-specific redirect target.
//! - `Const`: the only two justified exceptions: `search:` is omitted so the
//!   method reaches `SearchRouter`, and `output:` redirects to the dedicated
//!   `Output` sink instead of `Mountain`.
//! - `MUST` stay minimal: every other row is projected verbatim from
//!   `Common::Route::Swallow`; a new entry needs a reason (mechanism: typed
//!   `Reason` field rendered into the generated table).
//! - Refuses an exception whose pattern is absent from the Common declaration
//!   (mechanism: `RenderMountain::Fn` checks each pattern against the derived
//!   rows before rendering).
//!
//! ## Limits
//!
//! - Plain data: carries no rendering or provider logic.

/// One typed Mountain exception to the Common swallow projection.
pub(super) enum Enum {

	/// Drop a Common row from the Mountain table so the shim passes it through.
	Omit {
		/// Common channel pattern to omit.
		Pattern:&'static str,

		/// Why Mountain must not swallow this row.
		Reason:&'static str,
	},

	/// Redirect a Common row to a Mountain-specific target.
	Redirect {
		/// Common channel pattern to redirect.
		Pattern:&'static str,

		/// Mountain `RedirectTarget` variant name.
		Target:&'static str,

		/// Why Mountain redirects this row differently from Common's owner.
		Reason:&'static str,
	},
}

/// The only justified Mountain exceptions to `Common::Route::Swallow`.
pub(super) const Const:&[Enum] = &[
	Enum::Omit {

		Pattern:"search:",

		Reason:"NativeBus ack is empty; keep SearchRouter path",
	},

	Enum::Redirect {

		Pattern:"output:",

		Target:"Output",

		Reason:"Mountain's dedicated output channel sink",
	},
];

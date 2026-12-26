//! # Knowledge::Reconcile::Verdict: whether a receipt's artifact still matches its recorded attempt

/// Whether a receipt's artifact still matches its recorded attempt.
pub(in crate::Knowledge::Store::Reconcile) enum Enum {

	/// The bytes hash to the recorded attempt.
	Match,

	/// The bytes are readable and hash to something else.
	Drift,

	/// The artifact could not be read.
	Unreadable,
}

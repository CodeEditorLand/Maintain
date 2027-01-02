//! # Build::Coordinator::View::Options: bounds, deadline and ledger capacity of one coordinator session
/// Bounds, deadline and ledger capacity of one coordinator session.
#[derive(Clone, Debug)]
pub struct Struct {
	/// Bounded command mailbox of the session actor (clamped `1..=4096`).
	pub Capacity: usize,

	/// Bounded completion mailbox of the forwarding proactor (clamped
	/// `1..=4096`).
	pub Completion_Capacity: usize,

	/// Maximum admitted stage operations holding an `Operations` permit
	/// (clamped `1..=64`).
	pub Max_In_Flight: usize,

	/// Default per-stage deadline when `Stage_Spec::Timeout` is `None` (six
	/// hours; a cold release build can exceed one hour).
	pub Timeout: Duration,

	/// Bounded outcome ledger capacity (`0..=1024`; zero retains nothing and
	/// counts every record as dropped).
	pub Ledger: usize,
}

pub mod Default;

pub mod Normalized;

use std::time::Duration;

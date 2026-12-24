//! # Test::Gate::Committed::TrackModelCommittedFileMatchesFreshDerivation: The committed TrackModel module equals a fresh Lower::Track derivation.

use LibraryMaintain::Gate;

/// The committed TrackModel module equals a fresh Lower::Track derivation.
#[test]
fn Fn() {
	LibraryMaintain::Gate::Check::Surface::Track_Model_Check::Fn()
		.expect("committed TrackModel.rs matches the fresh derivation");
}

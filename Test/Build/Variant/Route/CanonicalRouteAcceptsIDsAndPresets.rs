//! # Test::Build::Variant::Route::CanonicalRouteAcceptsIDsAndPresets: CanonicalRouteAcceptsIDsAndPresets

#[test]
fn CanonicalRouteAcceptsIDsAndPresets() {
	assert_eq!(Canonical_Route("R30").as_deref(), Some("R30"));

	assert_eq!(Canonical_Route("r5").as_deref(), Some("R5"));

	assert_eq!(Canonical_Route("R1").as_deref(), Some("R1"));

	assert_eq!(Canonical_Route("R43").as_deref(), Some("R43"));

	assert_eq!(Canonical_Route("R44").as_deref(), Some("R44"));

	assert_eq!(Canonical_Route("R50").as_deref(), Some("R50"));

	assert_eq!(Canonical_Route("sidecar").as_deref(), Some("Sidecar"));

	assert_eq!(Canonical_Route("Offline").as_deref(), Some("Offline"));

	assert_eq!(Canonical_Route("R0"), None);

	assert_eq!(Canonical_Route("R51"), None);

	assert_eq!(Canonical_Route("R"), None);

	assert_eq!(Canonical_Route("Nope"), None);
}

use LibraryMaintain::Build::Resolution::Variant::Route::Canonical_Route::Fn;

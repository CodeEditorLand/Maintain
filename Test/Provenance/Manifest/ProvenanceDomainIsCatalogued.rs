//! # Test::Provenance::Manifest::ProvenanceDomainIsCatalogued: the shared derivation catalog lists Maintain.Provenance.

/// The shared derivation catalog lists Maintain.Provenance.
#[test]
fn ProvenanceDomainIsCatalogued() {
	let IDs = LibraryMaintain::Derivation::Catalog::IDs();

	assert!(
		IDs.contains(&"Maintain.Provenance"),
		"shared derivation catalog lists Maintain.Provenance: {IDs:?}"
	);
}

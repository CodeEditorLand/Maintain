//! # Derivation::Catalog::Behavior::List: every domain behavior adapter in catalog order
//!
//! ## Contract
//!
//! - `Fn() -> Vec<super::Struct::Struct>`: every behavior adapter in the historical catalog order; the registry owns the metadata.
//!
//! ## Limits
//!
//! - Ordering is behavior; `Catalog::All::Fn` pairs each row with `Registry::Derivations()` by id.

/// Every domain behaviour adapter; the registry owns the metadata.
pub(crate) fn Fn() -> Vec<super::Struct::Struct> {
	vec![
		super::Core::FactKeys::Fn(),

		super::Core::KnowledgeDCE::Fn(),

		super::Core::ServiceGraph::Fn(),

		super::Core::FeatureMatrix::Fn(),

		super::Core::FeatureCore::Fn(),

		super::Core::FeatureConformance::Fn(),

		super::Core::FeatureCoverage::Fn(),

		super::Tools::PlatformFreeze::Fn(),

		super::Tools::TauriSurface::Fn(),

		super::Tools::BuildConfig::Fn(),

		super::Tools::NLS::Fn(),

		super::Provenance::Provenance::Fn(),

		super::Provenance::RestFacts::Fn(),

		super::Provenance::ContributionGraph::Fn(),

		super::Provenance::Conformance::Fn(),

		super::Provenance::LanguageAssociations::Fn(),

		super::Provenance::AssetTables::Fn(),

		super::Codegen::CodegenDTO::Fn(),

		super::Codegen::ReactorDescriptors::Fn(),

		super::Codegen::CommandWire::Fn(),

		super::Codegen::TestBuildContract::Fn(),

		super::Policy::DecisionPolicy::Fn(),

		super::Policy::StateAuthority::Fn(),

		super::Policy::Ownership::Fn(),

		super::Policy::WorkspaceTopology::Fn(),

		super::Product::SelfSolution::Fn(),

		super::Product::Functionality::Fn(),

		super::Product::GroveAPIBridge::Fn(),

		super::Product::SourceInventory::Fn(),

	]
}

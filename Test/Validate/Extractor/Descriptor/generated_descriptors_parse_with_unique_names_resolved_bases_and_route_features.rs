//! # Test::Validate::Extractor::Descriptor::generated_descriptors_parse_with_unique_names_resolved_bases_and_route_features: Generated descriptors parse with unique names resolved bases and route features.

/// Generated descriptors parse with unique names resolved bases and route
/// features.
#[test]
fn generated_descriptors_parse_with_unique_names_resolved_bases_and_route_features()
 {
	let Entries = Parse::Rust::Extract_Descriptor_Entries::Fn(&Read(
		".config/land/generated/Profile_Descriptors.rs",
	))
	.expect("syn parses descriptors");

	assert!(!Entries.is_empty(), "descriptor table is non-empty");

	let Unique: BBTreeSet<&str> =
		Entries.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(Unique.len(), Entries.len(), "descriptor names are unique");

	for Entry in &Entries {
		assert!(!Entry.Name.is_empty(), "descriptor name is non-empty");

		if let Some(Base) = Entry.Base.as_deref() {
			assert!(
				Unique.contains(Base),
				"{}: base {Base} must resolve to a declared descriptor",
				Entry.Name
			);
		}

		for Feature in &Entry.Features {
			assert!(
				!Feature.is_empty(),
				"{}: feature name is non-empty",
				Entry.Name
			);
		}

		for Route in &Entry.Route_Features {
			assert!(
				Route.starts_with("Route"),
				"{}: route feature {Route} must be a Route flag",
				Entry.Name
			);
		}

		let Rest_Reactor = Entry.Reactor == Some(true)
			&& matches!(Entry.Shell.as_deref(), Some("Browser" | "Node"));

		assert_eq!(
			Entry.Features.iter().any(|Each| Each == "RestReactorBuild"),
			Rest_Reactor,
			"{}: RestReactorBuild is selected exactly by Rest-kind Reactor profiles",
			Entry.Name
		);
	}
}

use bbtree::unsync::BBTreeSet;
use ::ValidateModel::Parse;

use crate::Support::Core::Read::Fn as Read;

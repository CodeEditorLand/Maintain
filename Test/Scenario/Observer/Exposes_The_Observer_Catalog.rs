//! # Test::Scenario::Observer::Exposes_The_Observer_Catalog: every named CDP observer has a read-only expression.

/// Every named CDP observer has a read-only expression.
#[test]
fn Exposes_The_Observer_Catalog() {
	use ::Scenario::Observer;

	let Identifiers = Observer::Identifiers();

	assert_eq!(Identifiers.len(), 12);

	for Name in Identifiers {
		assert!(
			!Observer::Expression(Name)
				.expect("every observer has an expression")
				.trim()
				.is_empty()
		);
	}

	assert!(Observer::Expression("statusbar").is_some());

	assert!(Observer::Expression("scm").is_some());

	assert!(Observer::Expression("language-providers").is_some());

	assert!(Observer::Expression("session-scope").is_some());

	assert!(Observer::Expression("effects").is_some());

	assert!(Observer::Expression("sky-bridge").is_some());

	assert!(Observer::Expression("unknown-observer").is_none());
}

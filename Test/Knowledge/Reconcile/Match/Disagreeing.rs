//! # Test::Knowledge::Reconcile::Match::Disagreeing: A disagreeing pair reports both directions.

/// A disagreeing pair reports both directions.
#[test]
fn Disagreeing_Pair_Reports_Both_Directions() {

	let Each = crate::Support::Root::Fn("disagreeing");

	crate::Support::Plan::Fn(&Each, &["A", "B"]);

	crate::Support::Receipt::Fn(&Each, &["C"]);

	let Report = Reconcile::Fn::Fn(&Each).expect("the pair reconciles");

	assert_eq!(Report.Missing, vec!["A".to_string(), "B".to_string()]);

	assert_eq!(Report.Stale, vec!["C".to_string()]);

	TestSupport::Scratch::Clean::Fn(&Each);
}

use ::KnowledgeCore::Reconcile;

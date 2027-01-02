//! # Test::Scenario::Assertion::Evaluates_Typed_Assertion_Rules: the pure Assertion owner accepts exact, ordered, multiset, count, uniqueness, existence, numeric-bounds and predicate rules and fails duplicates, wrong bounds and missing paths.

/// The pure Assertion owner accepts exact, ordered, multiset, count, uniqueness, existence, numeric-bounds and predicate rules and fails duplicates, wrong bounds and missing paths.
#[test]
fn Evaluates_Typed_Assertion_Rules() {
	use ::Scenario::Assertion;

	let Actual = serde_json::json!({
		"count": 1,
		"entries": [
			{"ariaLabel": "check  Prettier", "id": "prettier.status"},
			{"ariaLabel": "Git", "id": "git.status"}
		],
		"id": "prettier.status"
	});

	let Rules = Assertion::Parse_List::Fn(
		r#"[
			{"kind":"equal","path":"id","expected":"prettier.status"},
			{"kind":"count","path":"entries","expected":2},
			{"kind":"unique-by-key","path":"entries","key":"id","expected":2},
			{"kind":"exists","path":"entries[0].ariaLabel"},
			{"kind":"absent","path":"entries[9].ariaLabel"},
			{"kind":"numeric-bounds","path":"count","minimum":1,"maximum":1},
			{"kind":"predicate","path":"entries[id=prettier.status][0].ariaLabel","operator":"contains","operand":"Prettier"},
			{"kind":"predicate","path":"entries[id=prettier.status][0].ariaLabel","operator":"occurs-once","operand":"Prettier"}
		]"#,
	)
	.expect("rules parse");

	let Outcome =
		Assertion::Evaluate_Outcome::Fn(&Actual, &Rules, "test", "step", None);

	assert_eq!(Outcome.Verdict, "PASS");

	assert_eq!(Outcome.Summary.Total, 8);

	assert_eq!(Outcome.Summary.Failed, 0);

	assert_eq!(Outcome.Results.len(), 8);

	assert!(Outcome.Results.iter().all(|Item| Item.Pass));

	let Wrong = Assertion::Parse_List::Fn(
		r#"[
			{"kind":"equal","path":"id","expected":"git.status"},
			{"kind":"array-equal","path":"entries","expected":[]},
			{"kind":"multiset-equal","path":"entries","expected":[{"id":"prettier.status"}]},
			{"kind":"unique-by-key","path":"entries","key":"ariaLabel"},
			{"kind":"numeric-bounds","path":"count","minimum":2},
			{"kind":"predicate","path":"id","operator":"starts-with","operand":"esbenp"},
			{"kind":"equal","path":"missing","expected":null}
		]"#,
	)
	.expect("wrong rules parse");

	let Failing = Assertion::Evaluate::Fn(&Actual, &Wrong);

	assert_eq!(Failing.len(), 7);

	assert!(
		Failing.iter().all(|Item| !Item.Pass),
		"every wrong assertion must fail"
	);
}

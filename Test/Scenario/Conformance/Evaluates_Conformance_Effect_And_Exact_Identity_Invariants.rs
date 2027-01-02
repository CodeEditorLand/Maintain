//! # Test::Scenario::Conformance::Evaluates_Conformance_Effect_And_Exact_Identity_Invariants: conformance exact normalized name and effect identity invariants pass the canonical fixture and refuse duplicates.

/// Conformance exact normalized name and effect identity invariants pass the canonical fixture and refuse duplicates.
#[test]
fn Evaluates_Conformance_Effect_And_Exact_Identity_Invariants() {
	use ::Scenario::Conformance;
	use serde_json::json;

	let mut Observations: BBTreeMap<String, serde_json::Value> =
		BBTreeMap::new();

	// Exact normalized accessible name: the canonical fixture passes and a
	// wrong aria label fails even though the visible text is unchanged.
	Observations.insert(
		String::from("statusbar"),
		json!({
			"entries": [{
				"ariaLabel": "check  Prettier",
				"ariaLabelNormalized": "check Prettier",
				"codiconClasses": ["codicon", "codicon-check"],
				"id": "esbenp.prettier-vscode.prettier.status",
				"text": "Prettier",
				"visible": true
			}]
		}),
	);

	let Statusbar_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[{"id":"prettier.once","kind":"status-item-once","observation":"statusbar","itemId":"prettier.status","text":"Prettier","ariaContains":"check","ariaEquals":"check Prettier","codiconContains":"codicon-check","requireVisible":true}]"#,
	)
	.expect("exact aria invariant parses");

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Statusbar_Rules,
			"test",
			"statusbar"
		)
		.Verdict,
		"PASS"
	);

	Observations.insert(
		String::from("statusbar"),
		json!({
			"entries": [{
				"ariaLabel": "Prettier",
				"ariaLabelNormalized": "Prettier",
				"codiconClasses": ["codicon", "codicon-check"],
				"id": "prettier.status",
				"text": "Prettier",
				"visible": true
			}]
		}),
	);

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Statusbar_Rules,
			"test",
			"statusbar"
		)
		.Verdict,
		"FAIL"
	);

	// Exact Git row multiset: duplicate SCM rows fail even when every expected
	// row exists and the provider identity is valid.
	Observations.insert(
		String::from("git"),

		json!({
			"porcelain": [
				{"indexStatus": " ", "path": "src/app.js", "worktreeStatus": "M"},
				{"indexStatus": "?", "path": "notes/untracked-note.txt", "worktreeStatus": "?"}
			]
		}),
	);

	Observations.insert(
		String::from("scm"),

		json!({
			"document": {
				"providerRows": 1,
				"rows": [
					{"groupLike": false, "hasResource": true, "name": "app.js", "text": "app.js M src", "tooltip": "Modified"},
					{"groupLike": false, "hasResource": true, "name": "app.js", "text": "app.js M src", "tooltip": "Modified"},
					{"groupLike": false, "hasResource": true, "name": "untracked-note.txt", "text": "untracked-note.txt U notes", "tooltip": "Untracked"}
				]
			},
			"domHandleIds": ["scm0"],
			"handleKeys": ["scm0"],
			"providerCount": 1,
			"providerCountContextKey": 1,
			"repositories": [{"handle": "scm0", "id": "scm0", "rootURI": "file:///D:/repo"}],
			"repositoryCount": 1,
			"servicePresent": true
		}),
	);

	let Rows_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[{"id":"rows.match-git","kind":"scm-rows-match-git","observation":"scm","gitObservation":"git"}]"#,
	)
	.expect("row multiset invariant parses");

	let Duplicate_Rows = Conformance::Outcome::Evaluate_Outcome::Fn(
		&Observations,
		&Rows_Rules,
		"test",
		"scm",
	);

	assert_eq!(Duplicate_Rows.Verdict, "FAIL");

	assert!(
		Duplicate_Rows.Results[0].Message.contains("duplicate rows"),
		"{}",
		Duplicate_Rows.Results[0].Message
	);

	// Effect ledger: one applied effect per kind passes, duplicates and
	// non-unit counters fail both invariants.
	Observations.insert(
		String::from("effects"),
		json!({
			"entries": [
				{"id": "edit1", "kind": "EditApplied", "requestId": "r1"},
				{"id": "toast1", "kind": "Toast", "requestId": "r1"}
			],
			"present": true
		}),
	);

	let Effect_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[
			{"id":"edit.once","kind":"effect-once-per-request","observation":"effects","effectKind":"EditApplied","requestId":"r1"},
			{"id":"toast.once","kind":"effect-once-per-request","observation":"effects","effectKind":"Toast","requestId":"r1"},
			{"id":"counters.unique","kind":"effect-counters-unique","observation":"effects"}
		]"#,
	)
	.expect("effect invariants parse");

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Effect_Rules,
			"test",
			"effects"
		)
		.Verdict,
		"PASS"
	);

	Observations.insert(
		String::from("effects"),
		json!({
			"entries": [
				{"id": "edit1", "kind": "EditApplied", "requestId": "r1"},
				{"id": "edit1", "kind": "EditApplied", "requestId": "r1"},
				{"count": 2, "id": "toast1", "kind": "Toast", "requestId": "r1"},
				{"id": "x", "kind": "Unknown", "requestId": "r1"}
			],
			"present": true
		}),
	);

	let Bad_Effects = Conformance::Outcome::Evaluate_Outcome::Fn(
		&Observations,
		&Effect_Rules,
		"test",
		"effects",
	);

	assert_eq!(Bad_Effects.Verdict, "FAIL");

	assert!(Bad_Effects.Results.iter().all(|Item| !Item.Pass));

	assert!(
		Bad_Effects.Results[2].Message.contains("duplicate effect targets")
	);

	assert!(
		Bad_Effects.Results[2].Message.contains("non-unit effect counters")
	);

	assert!(Bad_Effects.Results[2].Message.contains("unknown effect kinds"));

	// Nested `actual` observations let package-binding negative fixtures stay
	// inline without a launch.
	let mut Nested: BBTreeMap<String, serde_json::Value> = BBTreeMap::new();

	Nested.insert(
		String::from("actual"),

		json!({
			"extension": {"directory": "C:\\run\\extensions", "exists": true, "prettierExtensionPresent": true, "prettierExtensionValid": true},
			"package": {
				"build": {"declaredExecutableSHA256": "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789"},
				"executableExists": true,
				"executableSHA256": "ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789",
				"launchExecuted": true,
				"processID": 4242
			},
			"planned-run": {"effectiveExtensionRoot": "C:\\run\\extensions"}
		}),
	);

	let Binding_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[{"id":"package.binding","kind":"package-binding","expectedSHA256":"ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789","expectedPID":4242,"expectedExtensionRoot":"c:/run/extensions","requirePrettier":true,"requireLaunch":true}]"#,
	)
	.expect("nested binding invariant parses");

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Nested,
			&Binding_Rules,
			"test",
			"binding"
		)
		.Verdict,
		"PASS"
	);
}

use bbtree::unsync::BBTreeMap;

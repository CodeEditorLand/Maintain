//! # Test::Scenario::Conformance::Evaluates_Conformance_Invariants: conformance assertions evaluate DOM identity, provider uniqueness, once-only effects and round-trip invariants.

/// Conformance assertions evaluate DOM identity, provider uniqueness, once-only effects and round-trip invariants.
#[test]
fn Evaluates_Conformance_Invariants() {
	use ::Scenario::Conformance;
	use serde_json::json;

	let mut Observations: BBTreeMap<String, serde_json::Value> =
		BBTreeMap::new();

	Observations.insert(
		String::from("statusbar"),

		json!({
			"entries": [
				{"ariaLabel": "check  Prettier", "ariaLabelNormalized": "check Prettier", "codiconClasses": ["codicon", "codicon-check"], "id": "esbenp.prettier-vscode.prettier.status", "text": "Prettier", "title": null, "visible": true},
				{"ariaLabel": "0 Errors", "ariaLabelNormalized": "0 Errors", "codiconClasses": ["codicon", "codicon-error"], "id": "status.problems", "text": "0 0", "title": "Problems", "visible": true}
			]
		}),
	);

	let Statusbar_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[
			{"id":"prettier.once","kind":"status-item-once","observation":"statusbar","itemId":"prettier.status","text":"Prettier","ariaContains":"check","codiconContains":"codicon-check","requireVisible":true},
			{"id":"duplicates","kind":"statusbar-duplicates-absent","observation":"statusbar"}
		]"#,
	)
	.expect("statusbar invariants parse");

	let Statusbar = Conformance::Outcome::Evaluate_Outcome::Fn(
		&Observations,
		&Statusbar_Rules,
		"test",
		"statusbar",
	);

	assert_eq!(
		Statusbar.Verdict,
		"PASS",
		"{}",
		Conformance::Outcome::Summary_Text::Fn(&Statusbar)
	);

	Observations.insert(
		String::from("statusbar"),

		json!({
			"entries": [
				{"ariaLabel": "check  Prettier", "ariaLabelNormalized": "check Prettier", "codiconClasses": ["codicon-check"], "id": "prettier.status", "text": "Prettier", "title": "Prettier", "visible": true},
				{"ariaLabel": "check  Prettier", "ariaLabelNormalized": "check Prettier", "codiconClasses": ["codicon-check"], "id": "prettier.status", "text": "Prettier", "title": "Prettier", "visible": true}
			]
		}),
	);

	let Duplicate = Conformance::Outcome::Evaluate_Outcome::Fn(
		&Observations,
		&Statusbar_Rules,
		"test",
		"statusbar",
	);

	assert_eq!(Duplicate.Verdict, "FAIL");

	assert!(Duplicate.Results.iter().all(|Item| !Item.Pass));

	// SCM provider uniqueness + exact Git porcelain row multiset.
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
					{"groupLike": true, "hasResource": false, "name": "Changes", "text": "Changes 2"},
					{"ariaLabel": "app.js, Modified, src/app.js", "groupLike": false, "hasResource": true, "name": "app.js", "text": "app.js M src", "tooltip": "Modified"},
					{"ariaLabel": "untracked-note.txt, Untracked", "groupLike": false, "hasResource": true, "name": "untracked-note.txt", "text": "untracked-note.txt U notes", "tooltip": "Untracked"}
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

	let SCM_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[
			{"id":"provider.once","kind":"scm-provider-once","observation":"scm"},
			{"id":"rows.match-git","kind":"scm-rows-match-git","observation":"scm","gitObservation":"git"}
		]"#,
	)
	.expect("scm invariants parse");

	let SCM =
		Conformance::Outcome::Evaluate_Outcome::Fn(&Observations, &SCM_Rules, "test", "scm");

	assert_eq!(SCM.Verdict, "PASS", "{}", Conformance::Outcome::Summary_Text::Fn(&SCM));

	Observations.insert(
		String::from("scm"),

		json!({
			"document": {
				"providerRows": 1,
				"rows": [
					{"groupLike": true, "hasResource": false, "name": "Changes", "text": "Changes 2"},
					{"ariaLabel": "app.js, Modified, src/app.js", "groupLike": false, "hasResource": true, "name": "app.js", "text": "app.js M src", "tooltip": "Modified"},
					{"ariaLabel": "app.js, Modified, src/app.js", "groupLike": false, "hasResource": true, "name": "app.js", "text": "app.js M src", "tooltip": "Modified"},
					{"ariaLabel": "untracked-note.txt, Untracked", "groupLike": false, "hasResource": true, "name": "untracked-note.txt", "text": "untracked-note.txt U notes", "tooltip": "Untracked"}
				]
			},
			"domHandleIds": ["scm0", "scm9"],
			"handleKeys": ["scm0"],
			"providerCount": 2,
			"providerCountContextKey": 1,
			"repositories": [{"handle": "scm0", "id": "scm0", "rootURI": "file:///D:/repo"}],
			"repositoryCount": 1,
			"servicePresent": true
		}),
	);

	let Bad_SCM =
		Conformance::Outcome::Evaluate_Outcome::Fn(&Observations, &SCM_Rules, "test", "scm");

	assert_eq!(Bad_SCM.Verdict, "FAIL");

	assert!(Bad_SCM.Results.iter().all(|Item| !Item.Pass));

	// Edit-once and format-once over inline observations.
	Observations.insert(
		String::from("actual"),
		json!({
			"afterText": "MARKbase\n",
			"afterVersionId": 2,
			"beforeText": "base\n",
			"beforeVersionId": 1,
			"marker": "MARK",
			"settledText": "MARKbase\n",
			"settledVersionId": 2
		}),
	);

	let Edit_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[{"id":"edit.once","kind":"edit-once","observation":"actual","marker":"MARK","expectedText":"MARKbase\n"}]"#,
	)
	.expect("edit invariant parses");

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Edit_Rules,
			"test",
			"edit"
		)
		.Verdict,
		"PASS"
	);

	Observations.insert(
		String::from("actual"),
		json!({
			"afterText": "MARKMARKbase\n",
			"afterVersionId": 3,
			"beforeText": "base\n",
			"beforeVersionId": 1,
			"marker": "MARK",
			"settledText": "MARKMARKbase\n",
			"settledVersionId": 3
		}),
	);

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Edit_Rules,
			"test",
			"edit"
		)
		.Verdict,
		"FAIL"
	);

	Observations.insert(
		String::from("actual"),
		json!({
			"afterVersionId": 5,
			"beforeText": "const  value=1\n",
			"beforeVersionId": 4,
			"formattedText": "const value = 1;\n",
			"prettierStatusItemCount": 1,
			"secondAfterVersionId": 5,
			"secondFormattedText": "const value = 1;\n"
		}),
	);

	let Format_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[{"id":"format.once","kind":"format-once","observation":"actual","expectedText":"const value = 1;\n"}]"#,
	)
	.expect("format invariant parses");

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Format_Rules,
			"test",
			"format"
		)
		.Verdict,
		"PASS"
	);

	Observations.insert(
		String::from("actual"),
		json!({
			"afterVersionId": 5,
			"beforeText": "const  value=1\n",
			"beforeVersionId": 4,
			"formattedText": "const value = 1;\n",
			"prettierStatusItemCount": 2,
			"secondAfterVersionId": 6,
			"secondFormattedText": "const value = 1;\n"
		}),
	);

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Format_Rules,
			"test",
			"format"
		)
		.Verdict,
		"FAIL"
	);

	// One toast / dialog / command per request.
	Observations.insert(
		String::from("notifications"),

		json!({"ledger": [{"message": "LAND_CONFORMANCE_TOAST", "requestId": "r1"}], "toasts": [{"text": "LAND_CONFORMANCE_TOAST done"}]}),
	);

	Observations.insert(
		String::from("dialogs"),

		json!({"dialogCount": 1, "dialogs": [{"text": "LAND_CONFORMANCE_DIALOG", "title": "LAND_CONFORMANCE_DIALOG"}], "ledger": {"count": 1}}),
	);

	Observations.insert(
		String::from("commands"),

		json!({"ledger": [{"command": "land.conformance.record"}], "registeredCommands": ["land.conformance.record"]}),
	);

	let Once_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[
			{"id":"toast.once","kind":"toast-once-per-request","observation":"notifications","messageContains":"LAND_CONFORMANCE_TOAST"},
			{"id":"dialog.once","kind":"dialog-once-per-request","observation":"dialogs","titleContains":"LAND_CONFORMANCE_DIALOG"},
			{"id":"command.once","kind":"command-executed-once","observation":"commands","commandId":"land.conformance.record"}
		]"#,
	)
	.expect("once invariants parse");

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Once_Rules,
			"test",
			"once"
		)
		.Verdict,
		"PASS"
	);

	Observations.insert(
		String::from("notifications"),

		json!({"ledger": [{"requestId": "r1"}, {"requestId": "r2"}], "toasts": [{"text": "LAND_CONFORMANCE_TOAST one"}, {"text": "LAND_CONFORMANCE_TOAST two"}]}),
	);

	Observations.insert(
		String::from("dialogs"),

		json!({"dialogCount": 2, "dialogs": [{"title": "LAND_CONFORMANCE_DIALOG"}, {"title": "LAND_CONFORMANCE_DIALOG"}], "ledger": {"count": 2}}),
	);

	Observations.insert(
		String::from("commands"),

		json!({"ledger": [{"command": "land.conformance.record"}, {"command": "land.conformance.record"}], "registeredCommands": ["land.conformance.record"]}),
	);

	let Bad_Once = Conformance::Outcome::Evaluate_Outcome::Fn(
		&Observations,
		&Once_Rules,
		"test",
		"once",
	);

	assert_eq!(Bad_Once.Verdict, "FAIL");

	assert!(Bad_Once.Results.iter().all(|Item| !Item.Pass));

	// Language provider registries: unique keys/tuples and one wildcard.
	let mut Registries: serde_json::Map<String, serde_json::Value> =
		serde_json::Map::new();

	for Name in [
		"hoverProvider",
		"completionProvider",
		"definitionProvider",
		"documentSymbolProvider",
		"inlineCompletionsProvider",
		"renameProvider",
		"codeActionProvider",
		"workspaceSymbolProvider",
	] {
		Registries.insert(
			String::from(Name),

			json!({
				"entries": [{"methods": ["provide"], "providerKey": "h1", "selector": "{\"language\":\"*\"}", "selectorMethodKey": "s|provide"}],
				"present": true,
				"providerKeys": ["h1"],
				"selectorMethodKeys": ["s|provide"]
			}),
		);
	}

	Observations.insert(
		String::from("language-providers"),
		json!({"languageFeaturesPresent": true, "registries": Registries}),
	);

	let Language_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[{"id":"language.unique","kind":"language-providers-unique","observation":"language-providers"}]"#,
	)
	.expect("language invariant parses");

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Language_Rules,
			"test",
			"language"
		)
		.Verdict,
		"PASS"
	);

	Registries.insert(
		String::from("hoverProvider"),

		json!({
			"entries": [{"providerKey": "h1", "selector": "{\"language\":\"*\"}"}, {"providerKey": "h1", "selector": "{\"language\":\"*\"}"}],
			"present": true,
			"providerKeys": ["h1", "h1"],
			"selectorMethodKeys": ["s|provide", "s|provide"]
		}),
	);

	Observations.insert(
		String::from("language-providers"),
		json!({"languageFeaturesPresent": true, "registries": Registries}),
	);

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Language_Rules,
			"test",
			"language"
		)
		.Verdict,
		"FAIL"
	);

	// Extension-host log summary: all failure counts zero and Prettier
	// activated.
	Observations.insert(
		String::from("log"),
		json!({
			"analyzerErrorLineCount": 0,
			"documentRetrievalFailureCount": 0,
			"duplicateRegistrationCount": 0,
			"failedActivationCount": 0,
			"gitErrorLineCount": 0,
			"present": true,
			"prettierActivated": true,
			"prettierErrorLineCount": 0,
			"proposalViolationCount": 0,
			"providerFailedCount": 0,
			"relayTimeoutCount": 0,
			"segmentFound": true
		}),
	);

	let Log_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[{"id":"log.clean","kind":"extension-host-clean","observation":"log","requirePrettierActivated":true}]"#,
	)
	.expect("log invariant parses");

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(&Observations, &Log_Rules, "test", "log")
			.Verdict,
		"PASS"
	);

	Observations.insert(
		String::from("log"),
		json!({
			"analyzerErrorLineCount": 0,
			"documentRetrievalFailureCount": 0,
			"duplicateRegistrationCount": 0,
			"failedActivationCount": 1,
			"gitErrorLineCount": 0,
			"present": true,
			"prettierActivated": true,
			"prettierErrorLineCount": 0,
			"proposalViolationCount": 0,
			"providerFailedCount": 0,
			"relayTimeoutCount": 0,
			"segmentFound": true
		}),
	);

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(&Observations, &Log_Rules, "test", "log")
			.Verdict,
		"FAIL"
	);

	// Git Stage/Unstage round trip against real index observations.
	Observations.insert(
		String::from("stage"),

		json!({"cachedPaths": ["src/app.js"], "porcelain": [{"indexStatus": "M", "path": "src/app.js", "worktreeStatus": " "}]}),
	);

	Observations.insert(
		String::from("unstage"),

		json!({"cachedPaths": [], "porcelain": [{"indexStatus": " ", "path": "src/app.js", "worktreeStatus": "M"}]}),
	);

	let Round_Trip = Conformance::Invariant::Parse_List::Fn(
		r#"[{"id":"git.roundtrip","kind":"git-action-round-trip","stageObservation":"stage","unstageObservation":"unstage","path":"src/app.js","worktreeStatus":"M"}]"#,
	)
	.expect("round-trip invariant parses");

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Round_Trip,
			"test",
			"git"
		)
		.Verdict,
		"PASS"
	);

	Observations.insert(
		String::from("unstage"),

		json!({"cachedPaths": ["src/app.js"], "porcelain": [{"indexStatus": "M", "path": "src/app.js", "worktreeStatus": " "}]}),
	);

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Round_Trip,
			"test",
			"git"
		)
		.Verdict,
		"FAIL"
	);

	// Package binding invariant.
	Observations.insert(
		String::from("package"),

		json!({
			"build": {"declaredExecutableSHA256": "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789"},
			"executableExists": true,
			"executableSHA256": "ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789",
			"launchExecuted": false
		}),
	);

	Observations.insert(
		String::from("extension"),

		json!({"directory": "C:\\run\\profile-snapshot\\extensions", "exists": true, "prettierExtensionPresent": true, "prettierExtensionValid": true, "prettierExtensionVersion": "12.4.0"}),
	);

	Observations.insert(
		String::from("planned-run"),
		json!({"effectiveExtensionRoot": "C:\\run\\profile-snapshot\\extensions"}),
	);

	let Binding_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[{"id":"package.binding","kind":"package-binding","expectedSHA256":"ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789","expectedExtensionRoot":"c:/run/profile-snapshot/extensions","requirePrettier":true,"requireLaunch":false}]"#,
	)
	.expect("binding invariant parses");

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Binding_Rules,
			"test",
			"binding"
		)
		.Verdict,
		"PASS"
	);

	let Bad_Binding_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[{"id":"package.binding","kind":"package-binding","expectedSHA256":"FFFF","expectedPID":42,"expectedExtensionRoot":"C:\\other","requirePrettier":true,"requireLaunch":true}]"#,
	)
	.expect("bad binding invariant parses");

	let Bad_Binding = Conformance::Outcome::Evaluate_Outcome::Fn(
		&Observations,
		&Bad_Binding_Rules,
		"test",
		"binding",
	);

	assert_eq!(Bad_Binding.Verdict, "FAIL");

	assert!(Bad_Binding.Results[0].Message.contains("expected SHA-256"));

	assert!(Bad_Binding.Results[0].Message.contains("launchExecuted"));

	assert!(Bad_Binding.Results[0].Message.contains("process id"));

	assert!(Bad_Binding.Results[0].Message.contains("extension root"));
}

use bbtree::unsync::BBTreeMap;

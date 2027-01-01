//! # Scenario::Conformance: shared outcome invariants
//!
//! ## Contract
//!
//! - `Invariant`: the closed set of outcome invariants shared with the packaged
//!   verification harness: `status-item-once` (including optional exact
//!   normalized accessible name), `statusbar-duplicates-absent`,
//!   `dom-ids-unique`, `scm-provider-once`, `scm-rows-match-git`,
//!   `git-action-round-trip`, `edit-once`, `format-once`,
//!   `toast-once-per-request`, `dialog-once-per-request`,
//!   `command-executed-once`, `language-providers-unique`,
//!   `extension-host-clean`, `package-binding`, `effect-once-per-request` and
//!   `effect-counters-unique`.
//! - `Parse_List(Text) -> Result<Vec<Invariant>, String>`: parses and validates
//!   the `invariants` JSON argument of a `conformance-assert` step.
//! - `Evaluate_Outcome(Observations, Invariants, Scenario_ID, Step_ID) ->
//!   Assertion::Outcome`: evaluates every invariant against the named JSON
//!   observations captured by earlier steps and emits one
//!   `land.verification.outcome/1` document with per-invariant evidence
//!   (`expected`, `actual`, `pass`, `message`). The outcome schema is owned by
//!   `Assertion`; this module only supplies the invariant rules.
//! - Exactly one means `len == 1`; unique means no duplicate keys; a missing
//!   observation, ledger or version is a failure, never a silent pass.
//!   `scm-rows-match-git` compares the exact multiset (duplicate rows in the
//!   SCM tree fail even when every expected row is present); `package-binding`
//!   and other named-observation invariants also accept a nested `actual`
//!   observation (`{"package":{...},"extension":{...}}`) so negative-control
//!   fixtures stay inline without a launch.
//! - `MUST` stay pure: it reads only the observation map and never touches a
//!   file, socket or process.
//!
//! ## Limits
//!
//! - DOM interaction (Open/diff clicks, Stage/Unstage button clicks) is
//!   declared by the scenario's `cdp-evaluate` steps and packaged probe; these
//!   invariants verify the captured observations and the real Git index round
//!   trip recorded by `git-stage`/`git-unstage`.
//! - Effect invariants read the run-scoped `globalThis.__LAND_CONFORMANCE__`
//!   ledger or the Mountain DebugREPL `effects` snapshot; a missing ledger,
//!   entry without an `id` or counter above one fails instead of passing.

/// Schema identifier of the invariant vocabulary.
pub const INVARIANT_SCHEMA: &str = "land.verification.invariant/1";

fn Default_True() -> bool { true }

fn Default_Actual() -> String { String::from("actual") }

fn Default_Package_Observation() -> String { String::from("package") }

fn Default_Extension_Observation() -> String { String::from("extension") }

fn Default_Planned_Observation() -> String { String::from("planned-run") }

fn Default_Worktree_Status() -> String { String::from("M") }

fn Default_Effects_Observation() -> String { String::from("effects") }

fn Default_Expected_Count() -> usize { 1 }

/// One typed outcome invariant over named observations.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum Invariant {

	/// Exactly one status item with the canonical id suffix, visible text,
	/// accessible name and codicon; status item ids are unique.
	#[serde(rename = "status-item-once")]
	StatusItemOnce {
		/// Optional stable invariant identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// Status bar observation name.
		#[serde(rename = "observation")]
		Observation: String,

		/// Logical status item id (`prettier.status` matches both the exact id
		/// and an extension-prefixed
		/// `esbenp.prettier-vscode.prettier.status`).
		#[serde(rename = "itemId")]
		Item_ID: String,

		/// Exact normalized visible text.
		#[serde(rename = "text", default)]
		Text: Option<String>,

		/// Required substring of the normalized accessible name.
		#[serde(rename = "ariaContains", default)]
		Aria_Contains: Option<String>,

		/// Exact normalized accessible name.
		#[serde(rename = "ariaEquals", default)]
		Aria_Equals: Option<String>,

		/// Required codicon class substring.
		#[serde(rename = "codiconContains", default)]
		Codicon_Contains: Option<String>,

		/// Whether the matched item must be visible (default true).
		#[serde(rename = "requireVisible", default = "Default_True")]
		Require_Visible: bool,
	},

	/// No duplicate non-empty aria label, title, text or id across status
	/// items.
	#[serde(rename = "statusbar-duplicates-absent")]
	StatusbarDuplicatesAbsent {
		/// Optional stable invariant identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// Status bar observation name.
		#[serde(rename = "observation")]
		Observation: String,
	},

	/// Workbench DOM ids are present and unique.
	#[serde(rename = "dom-ids-unique")]
	DomIDsUnique {
		/// Optional stable invariant identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// DOM id observation name.
		#[serde(rename = "observation")]
		Observation: String,
	},

	/// Exactly one SCM provider: service count, context key, repository count,
	/// distinct provider ids/roots, handles, DOM provider rows and DOM handle
	/// ids all agree on one provider.
	#[serde(rename = "scm-provider-once")]
	SCMProviderOnce {
		/// Optional stable invariant identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// SCM observation name.
		#[serde(rename = "observation")]
		Observation: String,
	},

	/// Exact SCM DOM row multiset (`basename|untracked|staged|modified`) versus
	/// the real Git porcelain observation.
	#[serde(rename = "scm-rows-match-git")]
	SCMRowsMatchGit {
		/// Optional stable invariant identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// SCM observation name.
		#[serde(rename = "observation")]
		Observation: String,

		/// Git fixture observation name.
		#[serde(rename = "gitObservation")]
		Git_Observation: String,
	},

	/// Real Git index round trip: Stage moved the path into `cachedPaths` and
	/// the index status; Unstage removed it from the index and restored the
	/// worktree-only status.
	#[serde(rename = "git-action-round-trip")]
	GitActionRoundTrip {
		/// Optional stable invariant identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// Git observation captured after staging.
		#[serde(rename = "stageObservation")]
		Stage_Observation: String,

		/// Git observation captured after unstaging.
		#[serde(rename = "unstageObservation")]
		Unstage_Observation: String,

		/// Relative path staged and unstaged.
		#[serde(rename = "path")]
		Path: String,

		/// Expected worktree status after unstaging (default `M`).
		#[serde(
			rename = "worktreeStatus",
			default = "Default_Worktree_Status"
		)]
		Worktree_Status: String,
	},

	/// One edit applied exactly once: exact text, one marker occurrence,
	/// version delta one and a stable settled value/version.
	#[serde(rename = "edit-once")]
	EditOnce {
		/// Optional stable invariant identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// Observation name; defaults to the inline `actual` observation.
		#[serde(rename = "observation", default = "Default_Actual")]
		Observation: String,

		/// Unique marker inserted by the edit.
		#[serde(rename = "marker")]
		Marker: String,

		/// Exact expected text after the edit.
		#[serde(rename = "expectedText", default)]
		Expected_Text: Option<String>,

		/// Expected version delta (default 1).
		#[serde(
			rename = "expectedVersionDelta",
			default = "Default_Version_Delta"
		)]
		Expected_Version_Delta: i64,
	},

	/// One format pass: text changed to the exact expected formatted text, a
	/// second format is idempotent and does not advance the version again.
	#[serde(rename = "format-once")]
	FormatOnce {
		/// Optional stable invariant identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// Observation name; defaults to the inline `actual` observation.
		#[serde(rename = "observation", default = "Default_Actual")]
		Observation: String,

		/// Exact expected formatted text.
		#[serde(rename = "expectedText")]
		Expected_Text: String,
	},

	/// Exactly one visible toast containing the message and exactly one ledger
	/// record for the request.
	#[serde(rename = "toast-once-per-request")]
	ToastOncePerRequest {
		/// Optional stable invariant identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// Notification observation name.
		#[serde(rename = "observation")]
		Observation: String,

		/// Required substring of the toast text.
		#[serde(rename = "messageContains")]
		Message_Contains: String,
	},

	/// Exactly one dialog containing the title and exactly one ledger record
	/// for the request.
	#[serde(rename = "dialog-once-per-request")]
	DialogOncePerRequest {
		/// Optional stable invariant identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// Dialog observation name.
		#[serde(rename = "observation")]
		Observation: String,

		/// Required substring of the dialog title.
		#[serde(rename = "titleContains")]
		Title_Contains: String,
	},

	/// The command is registered and its execution ledger records exactly one
	/// execution for the request.
	#[serde(rename = "command-executed-once")]
	CommandExecutedOnce {
		/// Optional stable invariant identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// Command observation name.
		#[serde(rename = "observation")]
		Observation: String,

		/// Command identifier.
		#[serde(rename = "commandId")]
		Command_ID: String,
	},

	/// The effect ledger records exactly one applied effect of one kind for the
	/// request/correlation/object identity, with total multiplicity one.
	#[serde(rename = "effect-once-per-request")]
	EffectOncePerRequest {
		/// Optional stable invariant identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// Effect-ledger observation name (default `effects`).
		#[serde(
			rename = "observation",
			default = "Default_Effects_Observation"
		)]
		Observation: String,

		/// Closed effect kind (`EditApplied`, `WorkspaceEdit`, `Dialog`,
		/// `Toast`, `CommandExecuted`, `FileStaged`, `ProviderRegistered`).
		#[serde(rename = "effectKind")]
		Effect_Kind: String,

		/// Optional request identity filter.
		#[serde(rename = "requestId", default)]
		Request_ID: Option<String>,

		/// Optional correlation identity filter.
		#[serde(rename = "correlationId", default)]
		Correlation_ID: Option<String>,

		/// Optional object id filter.
		#[serde(rename = "objectId", default)]
		Object_ID: Option<String>,

		/// Optional object handle filter.
		#[serde(rename = "handle", default)]
		Handle: Option<String>,

		/// Expected total multiplicity (default 1).
		#[serde(rename = "expectedCount", default = "Default_Expected_Count")]
		Expected_Count: usize,
	},

	/// Effect counters and object identities are unique: no duplicate
	/// `(kind, identity)` entries, no counter above one, no unknown kind.
	#[serde(rename = "effect-counters-unique")]
	EffectCountersUnique {
		/// Optional stable invariant identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// Effect-ledger observation name (default `effects`).
		#[serde(
			rename = "observation",
			default = "Default_Effects_Observation"
		)]
		Observation: String,
	},

	/// Every gated language provider registry is present with entries, unique
	/// provider keys, unique selector+method tuples, no anonymous provider key
	/// and exactly one wildcard provider (codeAction/workspaceSymbol excepted).
	#[serde(rename = "language-providers-unique")]
	LanguageProvidersUnique {
		/// Optional stable invariant identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// Language provider observation name.
		#[serde(rename = "observation")]
		Observation: String,
	},

	/// Extension-host log is present, run-scoped and clean: zero failed
	/// activations, git/Prettier errors, proposal violations, duplicate
	/// registrations, provider failures, relay timeouts and retrieval failures.
	#[serde(rename = "extension-host-clean")]
	ExtensionHostClean {
		/// Optional stable invariant identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// Log summary observation name.
		#[serde(rename = "observation")]
		Observation: String,

		/// Whether the real Prettier extension must appear activated.
		#[serde(rename = "requirePrettierActivated", default = "Default_True")]
		Require_Prettier_Activated: bool,
	},

	/// Package/process/extension binding: executable SHA-256 recorded, declared
	/// BUILD.json hash matches, expected SHA-256/PID/extension root match and
	/// the real Prettier manifest is valid.
	#[serde(rename = "package-binding")]
	PackageBinding {
		/// Optional stable invariant identifier.
		#[serde(rename = "id", default)]
		ID: Option<String>,

		/// Package observation name (default `package`).
		#[serde(
			rename = "packageObservation",
			default = "Default_Package_Observation"
		)]
		Package_Observation: String,

		/// Extension directory observation name (default `extension`).
		#[serde(
			rename = "extensionObservation",
			default = "Default_Extension_Observation"
		)]
		Extension_Observation: String,

		/// Planned run observation name (default `planned-run`).
		#[serde(
			rename = "plannedObservation",
			default = "Default_Planned_Observation"
		)]
		Planned_Observation: String,

		/// Expected executable SHA-256.
		#[serde(rename = "expectedSHA256", default)]
		Expected_SHA256: Option<String>,

		/// Expected process id.
		#[serde(rename = "expectedPID", default)]
		Expected_PID: Option<u32>,

		/// Expected effective extension root.
		#[serde(rename = "expectedExtensionRoot", default)]
		Expected_Extension_Root: Option<String>,

		/// Whether the real Prettier extension manifest must be valid.
		#[serde(rename = "requirePrettier", default = "Default_True")]
		Require_Prettier: bool,

		/// Whether a real launch must have been executed (attach-only reports
		/// carry `launchExecuted: false` and fail this check).
		#[serde(rename = "requireLaunch", default)]
		Require_Launch: bool,
	},
}

fn Default_Version_Delta() -> i64 { 1 }

impl Invariant {
	/// The wire spelling of one invariant kind.
	pub fn Kind(&self) -> &'static str {
		match self {
			Self::StatusItemOnce { .. } => "status-item-once",

			Self::StatusbarDuplicatesAbsent { .. } => {
				"statusbar-duplicates-absent"
			},

			Self::DomIDsUnique { .. } => "dom-ids-unique",

			Self::SCMProviderOnce { .. } => "scm-provider-once",

			Self::SCMRowsMatchGit { .. } => "scm-rows-match-git",

			Self::GitActionRoundTrip { .. } => "git-action-round-trip",

			Self::EditOnce { .. } => "edit-once",

			Self::FormatOnce { .. } => "format-once",

			Self::ToastOncePerRequest { .. } => "toast-once-per-request",

			Self::DialogOncePerRequest { .. } => "dialog-once-per-request",

			Self::CommandExecutedOnce { .. } => "command-executed-once",

			Self::EffectOncePerRequest { .. } => "effect-once-per-request",

			Self::EffectCountersUnique { .. } => "effect-counters-unique",

			Self::LanguageProvidersUnique { .. } => "language-providers-unique",

			Self::ExtensionHostClean { .. } => "extension-host-clean",

			Self::PackageBinding { .. } => "package-binding",
		}
	}

	/// The stable invariant identifier when declared.
	pub fn Identifier(&self) -> Option<&str> {
		match self {
			Self::StatusItemOnce { ID, .. }
			| Self::StatusbarDuplicatesAbsent { ID, .. }
			| Self::DomIDsUnique { ID, .. }
			| Self::SCMProviderOnce { ID, .. }
			| Self::SCMRowsMatchGit { ID, .. }
			| Self::GitActionRoundTrip { ID, .. }
			| Self::EditOnce { ID, .. }
			| Self::FormatOnce { ID, .. }
			| Self::ToastOncePerRequest { ID, .. }
			| Self::DialogOncePerRequest { ID, .. }
			| Self::CommandExecutedOnce { ID, .. }
			| Self::EffectOncePerRequest { ID, .. }
			| Self::EffectCountersUnique { ID, .. }
			| Self::LanguageProvidersUnique { ID, .. }
			| Self::ExtensionHostClean { ID, .. }
			| Self::PackageBinding { ID, .. } => ID.as_deref(),
		}
	}

	/// Refuses a malformed invariant rule before the scenario runs.
	pub fn Validate(&self) -> Result<(), String> {
		match self {
			Self::StatusItemOnce { Observation, Item_ID, .. } => {
				Require_Text("status-item-once", "observation", Observation)?;

				Require_Text("status-item-once", "itemId", Item_ID)
			},

			Self::StatusbarDuplicatesAbsent { Observation, .. }
			| Self::DomIDsUnique { Observation, .. }
			| Self::SCMProviderOnce { Observation, .. }
			| Self::LanguageProvidersUnique { Observation, .. } => {
				Require_Text(self.Kind(), "observation", Observation)
			},

			Self::SCMRowsMatchGit { Observation, Git_Observation, .. } => {
				Require_Text("scm-rows-match-git", "observation", Observation)?;

				Require_Text(
					"scm-rows-match-git",
					"gitObservation",
					Git_Observation,
				)
			},

			Self::GitActionRoundTrip {
				Stage_Observation,
				Unstage_Observation,
				Path,
				..
			} => {
				Require_Text(
					"git-action-round-trip",
					"stageObservation",
					Stage_Observation,
				)?;

				Require_Text(
					"git-action-round-trip",
					"unstageObservation",
					Unstage_Observation,
				)?;

				Require_Text("git-action-round-trip", "path", Path)
			},

			Self::EditOnce { Marker, Observation, .. } => {
				Require_Text("edit-once", "observation", Observation)?;

				Require_Text("edit-once", "marker", Marker)
			},

			Self::FormatOnce { Expected_Text, Observation, .. } => {
				Require_Text("format-once", "observation", Observation)?;

				Require_Text("format-once", "expectedText", Expected_Text)
			},

			Self::ToastOncePerRequest {
				Observation, Message_Contains, ..
			} => {
				Require_Text(
					"toast-once-per-request",
					"observation",
					Observation,
				)?;

				Require_Text(
					"toast-once-per-request",
					"messageContains",
					Message_Contains,
				)
			},

			Self::DialogOncePerRequest {
				Observation, Title_Contains, ..
			} => {
				Require_Text(
					"dialog-once-per-request",
					"observation",
					Observation,
				)?;

				Require_Text(
					"dialog-once-per-request",
					"titleContains",
					Title_Contains,
				)
			},

			Self::CommandExecutedOnce { Observation, Command_ID, .. } => {
				Require_Text(
					"command-executed-once",
					"observation",
					Observation,
				)?;

				Require_Text("command-executed-once", "commandId", Command_ID)
			},

			Self::EffectOncePerRequest {
				Observation,
				Effect_Kind,
				Expected_Count,
				..
			} => {
				Require_Text(
					"effect-once-per-request",
					"observation",
					Observation,
				)?;

				Require_Text(
					"effect-once-per-request",
					"effectKind",
					Effect_Kind,
				)?;

				if *Expected_Count == 0 {
					return Err(String::from(
						"invariant effect-once-per-request needs a positive expectedCount",
					));
				}

				Ok(())
			},

			Self::EffectCountersUnique { Observation, .. } => {
				Require_Text(
					"effect-counters-unique",
					"observation",
					Observation,
				)
			},

			Self::ExtensionHostClean { Observation, .. } => {
				Require_Text("extension-host-clean", "observation", Observation)
			},

			Self::PackageBinding {
				Package_Observation,
				Extension_Observation,
				Planned_Observation,
				..
			} => {
				Require_Text(
					"package-binding",
					"packageObservation",
					Package_Observation,
				)?;

				Require_Text(
					"package-binding",
					"extensionObservation",
					Extension_Observation,
				)?;

				Require_Text(
					"package-binding",
					"plannedObservation",
					Planned_Observation,
				)
			},
		}
	}
}

/// Parses a JSON invariant array (or one invariant object) and validates it.
pub fn Parse_List(Text: &str) -> Result<Vec<Invariant>, String> {
	let Trimmed = Text.trim();

	if Trimmed.is_empty() {
		return Ok(Vec::new());
	}

	let Parsed: Value = serde_json::from_str(Trimmed)
		.map_err(|Error| format!("invariants JSON: {Error}"))?;

	let mut Invariants: Vec<Invariant> = Vec::new();

	match Parsed {
		Value::Array(Items) => {
			for (Index, Item) in Items.into_iter().enumerate() {
				let Invariant: Invariant = serde_json::from_value(Item)
					.map_err(|Error| {
						format!("invariant {}: {Error}", Index + 1)
					})?;

				Invariant.Validate()?;

				Invariants.push(Invariant);
			}
		},

		Value::Object(_) => {
			let Invariant: Invariant = serde_json::from_value(Parsed)
				.map_err(|Error| format!("invariant: {Error}"))?;

			Invariant.Validate()?;

			Invariants.push(Invariant);
		},

		_ => {
			return Err(String::from(
				"invariants must be a JSON array or object",
			));
		},
	}

	Ok(Invariants)
}

/// Evaluates every invariant into one evidence row each.
pub fn Evaluate(
	Observations: &BBTreeMap<String, Value>,

	Invariants: &[Invariant],
) -> Vec<Evidence> {
	let mut Results: Vec<Evidence> = Vec::new();

	for (Index, Rule) in Invariants.iter().enumerate() {
		let ID = Rule
			.Identifier()
			.map(str::to_string)
			.unwrap_or_else(|| format!("invariants[{Index}]"));

		let (Expected, Actual, Pass, Message) =
			Evaluate_Rule(Observations, Rule);

		Results.push(Evidence {
			ID,

			Kind: Rule.Kind().to_string(),

			Path: None,

			Expected,

			Actual,

			Pass,

			Message,
		});
	}

	Results
}

/// Evaluates one invariant list into a full outcome document.
pub fn Evaluate_Outcome(
	Observations: &BBTreeMap<String, Value>,

	Invariants: &[Invariant],

	Scenario_ID: &str,

	Step_ID: &str,
) -> Outcome {
	let Results = Evaluate(Observations, Invariants);

	let Total = Results.len();

	let Passed = Results.iter().filter(|Item| Item.Pass).count();

	let Failed = Total - Passed;

	Outcome {
		Schema: String::from(OUTCOME_SCHEMA),

		Scenario_ID: Scenario_ID.to_string(),

		Step_ID: Step_ID.to_string(),

		Observation: None,

		Generated_At: super::Report::Timestamp(),

		Results,

		Summary: Outcome_Summary { Total, Passed, Failed },

		Verdict: String::from(if Failed == 0 { "PASS" } else { "FAIL" }),
	}
}

/// One-line summary plus every failed invariant message.
pub fn Summary_Text(Outcome: &Outcome) -> String {
	let mut Text = format!(
		"invariants {}/{} passed",
		Outcome.Summary.Passed, Outcome.Summary.Total
	);

	for Item in &Outcome.Results {
		if !Item.Pass {
			let _ = write!(Text, "; {} failed: {}", Item.ID, Item.Message);
		}
	}

	Text
}

/// Evaluates one invariant rule against the observation map.
fn Evaluate_Rule(
	Observations: &BBTreeMap<String, Value>,

	Rule: &Invariant,
) -> (Value, Value, bool, String) {
	match Rule {
		Invariant::StatusItemOnce {
			Observation,
			Item_ID,
			Text,
			Aria_Contains,
			Aria_Equals,
			Codicon_Contains,
			Require_Visible,
			..
		} => {
			Evaluate_Status_Item_Once(
				Observations,
				Observation,
				Item_ID,
				Text.as_deref(),
				Aria_Contains.as_deref(),
				Aria_Equals.as_deref(),
				Codicon_Contains.as_deref(),
				*Require_Visible,
			)
		},

		Invariant::StatusbarDuplicatesAbsent { Observation, .. } => {
			Evaluate_Statusbar_Duplicates(Observations, Observation)
		},

		Invariant::DomIDsUnique { Observation, .. } => {
			Evaluate_Dom_IDs(Observations, Observation)
		},

		Invariant::SCMProviderOnce { Observation, .. } => {
			Evaluate_SCM_Provider_Once(Observations, Observation)
		},

		Invariant::SCMRowsMatchGit { Observation, Git_Observation, .. } => {
			Evaluate_SCM_Rows_Match_Git(
				Observations,
				Observation,
				Git_Observation,
			)
		},

		Invariant::GitActionRoundTrip {
			Stage_Observation,
			Unstage_Observation,
			Path,
			Worktree_Status,
			..
		} => {
			Evaluate_Git_Round_Trip(
				Observations,
				Stage_Observation,
				Unstage_Observation,
				Path,
				Worktree_Status,
			)
		},

		Invariant::EditOnce {
			Observation,
			Marker,
			Expected_Text,
			Expected_Version_Delta,
			..
		} => {
			Evaluate_Edit_Once(
				Observations,
				Observation,
				Marker,
				Expected_Text.as_deref(),
				*Expected_Version_Delta,
			)
		},

		Invariant::FormatOnce { Observation, Expected_Text, .. } => {
			Evaluate_Format_Once(Observations, Observation, Expected_Text)
		},

		Invariant::ToastOncePerRequest {
			Observation,
			Message_Contains,
			..
		} => Evaluate_Toast_Once(Observations, Observation, Message_Contains),

		Invariant::DialogOncePerRequest {
			Observation, Title_Contains, ..
		} => Evaluate_Dialog_Once(Observations, Observation, Title_Contains),

		Invariant::CommandExecutedOnce { Observation, Command_ID, .. } => {
			Evaluate_Command_Once(Observations, Observation, Command_ID)
		},

		Invariant::EffectOncePerRequest {
			Observation,
			Effect_Kind,
			Request_ID,
			Correlation_ID,
			Object_ID,
			Handle,
			Expected_Count,
			..
		} => {
			Evaluate_Effect_Once(
				Observations,
				Observation,
				Effect_Kind,
				Request_ID.as_deref(),
				Correlation_ID.as_deref(),
				Object_ID.as_deref(),
				Handle.as_deref(),
				*Expected_Count,
			)
		},

		Invariant::EffectCountersUnique { Observation, .. } => {
			Evaluate_Effect_Counters(Observations, Observation)
		},

		Invariant::LanguageProvidersUnique { Observation, .. } => {
			Evaluate_Language_Providers(Observations, Observation)
		},

		Invariant::ExtensionHostClean {
			Observation,
			Require_Prettier_Activated,
			..
		} => {
			Evaluate_Extension_Host_Clean(
				Observations,
				Observation,
				*Require_Prettier_Activated,
			)
		},

		Invariant::PackageBinding {
			Package_Observation,
			Extension_Observation,
			Planned_Observation,
			Expected_SHA256,
			Expected_PID,
			Expected_Extension_Root,
			Require_Prettier,
			Require_Launch,
			..
		} => {
			Evaluate_Package_Binding(
				Observations,
				Package_Observation,
				Extension_Observation,
				Planned_Observation,
				Expected_SHA256.as_deref(),
				*Expected_PID,
				Expected_Extension_Root.as_deref(),
				*Require_Prettier,
				*Require_Launch,
			)
		},
	}
}

fn Evaluate_Status_Item_Once(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,

	Item_ID: &str,

	Text: Option<&str>,

	Aria_Contains: Option<&str>,

	Aria_Equals: Option<&str>,

	Codicon_Contains: Option<&str>,

	Require_Visible: bool,
) -> (Value, Value, bool, String) {
	let Expected = json!({
		"ariaContains": Aria_Contains,
		"ariaEquals": Aria_Equals,
		"codiconContains": Codicon_Contains,
		"count": 1,
		"itemId": Item_ID,
		"requireVisible": Require_Visible,
		"text": Text,
	});

	let Entries = Array_At(
		match Named_Observation(Observations, Observation) {
			Ok(Value) => Value,

			Err(Message) => return (Expected, Value::Null, false, Message),
		},
		"entries",
	);

	let Suffix = format!(".{Item_ID}");

	let Matches: Vec<&Value> = Entries
		.iter()
		.copied()
		.filter(|Entry| {
			let ID = Text_At(Entry, "id");

			ID == Item_ID || ID.ends_with(&Suffix)
		})
		.collect();

	let IDs: Vec<String> = Entries
		.iter()
		.map(|Entry| Text_At(Entry, "id"))
		.filter(|ID| !ID.is_empty())
		.collect();

	let Duplicate_IDs = Duplicate_Values(&IDs);

	let mut Problems: Vec<String> = Vec::new();

	if Matches.len() != 1 {
		Problems.push(format!(
			"status item `{Item_ID}` count {} (expected 1)",
			Matches.len()
		));
	}

	if !Duplicate_IDs.is_empty() {
		Problems.push(format!(
			"duplicate status ids: {}",
			Duplicate_IDs.join(", ")
		));
	}

	if let Some(First) = Matches.first().copied() {
		if Require_Visible && Bool_At(First, "visible") != Some(true) {
			Problems.push(String::from("item is not visible"));
		}

		if let Some(Expected_Text) = Text {
			let Actual_Text = Normalize_Whitespace(&Text_At(First, "text"));

			if Actual_Text != Normalize_Whitespace(Expected_Text) {
				Problems
					.push(format!("text `{Actual_Text}` != `{Expected_Text}`"));
			}
		}

		if let Some(Contains) = Aria_Contains {
			let Normalized =
				Normalize_Whitespace(&Text_At(First, "ariaLabelNormalized"));

			let Effective = if Normalized.is_empty() {
				Normalize_Whitespace(&Text_At(First, "ariaLabel"))
			} else {
				Normalized
			};

			if !Effective.contains(Contains) {
				Problems.push(format!(
					"aria `{Effective}` does not contain `{Contains}`"
				));
			}
		}

		if let Some(Expected_Aria) = Aria_Equals {
			let Normalized =
				Normalize_Whitespace(&Text_At(First, "ariaLabelNormalized"));

			let Effective = if Normalized.is_empty() {
				Normalize_Whitespace(&Text_At(First, "ariaLabel"))
			} else {
				Normalized
			};

			let Expected_Normalized = Normalize_Whitespace(Expected_Aria);

			if Effective != Expected_Normalized {
				Problems.push(format!(
					"aria `{Effective}` != `{Expected_Normalized}`"
				));
			}
		}

		if let Some(Contains) = Codicon_Contains {
			let Classes: Vec<String> = Array_At(First, "codiconClasses")
				.iter()
				.map(|Item| Item.as_str().unwrap_or("").to_string())
				.collect();

			if !Classes.iter().any(|Class| Class.contains(Contains)) {
				Problems.push(format!(
					"codicon classes {:?} do not contain `{Contains}`",
					Classes
				));
			}
		}
	}

	Finalize(
		Expected,
		json!({
			"duplicateIds": Duplicate_IDs,
			"matchCount": Matches.len(),
			"matches": Matches,
		}),
		Problems,
	)
}

fn Evaluate_Statusbar_Duplicates(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,
) -> (Value, Value, bool, String) {
	let Expected = json!({
		"duplicateAriaLabels": [],
		"duplicateIds": [],
		"duplicateTexts": [],
		"duplicateTitles": [],
	});

	let Entries = Array_At(
		match Named_Observation(Observations, Observation) {
			Ok(Value) => Value,

			Err(Message) => return (Expected, Value::Null, false, Message),
		},
		"entries",
	);

	let mut Aria: Vec<String> = Vec::new();

	let mut Titles: Vec<String> = Vec::new();

	let mut Texts: Vec<String> = Vec::new();

	let mut IDs: Vec<String> = Vec::new();

	for Entry in &Entries {
		let Normalized =
			Normalize_Whitespace(&Text_At(Entry, "ariaLabelNormalized"));

		Aria.push(if Normalized.is_empty() {
			Normalize_Whitespace(&Text_At(Entry, "ariaLabel"))
		} else {
			Normalized
		});

		Titles.push(Normalize_Whitespace(&Text_At(Entry, "title")));

		Texts.push(Normalize_Whitespace(&Text_At(Entry, "text")));

		IDs.push(Text_At(Entry, "id"));
	}

	let Duplicate_Aria = Duplicate_Values(&Aria);

	let Duplicate_Titles = Duplicate_Values(&Titles);

	let Duplicate_Texts = Duplicate_Values(&Texts);

	let Duplicate_IDs = Duplicate_Values(&IDs);

	let mut Problems: Vec<String> = Vec::new();

	if !Duplicate_Aria.is_empty() {
		Problems.push(format!(
			"duplicate aria labels: {}",
			Duplicate_Aria.join(", ")
		));
	}

	if !Duplicate_Titles.is_empty() {
		Problems
			.push(format!("duplicate titles: {}", Duplicate_Titles.join(", ")));
	}

	if !Duplicate_Texts.is_empty() {
		Problems
			.push(format!("duplicate texts: {}", Duplicate_Texts.join(", ")));
	}

	if !Duplicate_IDs.is_empty() {
		Problems.push(format!("duplicate ids: {}", Duplicate_IDs.join(", ")));
	}

	Finalize(
		Expected,
		json!({
			"duplicateAriaLabels": Duplicate_Aria,
			"duplicateIds": Duplicate_IDs,
			"duplicateTexts": Duplicate_Texts,
			"duplicateTitles": Duplicate_Titles,
		}),
		Problems,
	)
}

fn Evaluate_Dom_IDs(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,
) -> (Value, Value, bool, String) {
	let Expected = json!({"ids": "unique and non-empty", "rootPresent": true});

	let Observed = match Named_Observation(Observations, Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Root = Bool_At(Observed, "rootPresent").unwrap_or(false);

	let IDs: Vec<String> = Array_At(Observed, "ids")
		.iter()
		.map(|Item| Item.as_str().unwrap_or("").to_string())
		.collect();

	let Duplicates = Duplicate_Values(&IDs);

	let mut Problems: Vec<String> = Vec::new();

	if !Root {
		Problems.push(String::from("workbench root missing"));
	}

	if IDs.is_empty() {
		Problems.push(String::from("no DOM ids observed"));
	}

	if !Duplicates.is_empty() {
		Problems.push(format!("duplicate DOM ids: {}", Duplicates.join(", ")));
	}

	Finalize(
		Expected,
		json!({
			"count": IDs.len(),
			"distinct": Distinct_Count(&IDs),
			"duplicates": Duplicates,
			"rootPresent": Root,
		}),
		Problems,
	)
}

fn Evaluate_SCM_Provider_Once(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,
) -> (Value, Value, bool, String) {
	let Expected = json!({
		"distinctProviderIds": 1,
		"distinctRootUris": 1,
		"providerCount": 1,
		"providerCountContextKey": 1,
		"providerRows": 1,
		"repositoryCount": 1,
		"servicePresent": true,
	});

	let Observed = match Named_Observation(Observations, Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Repositories = Array_At(Observed, "repositories");

	let Provider_IDs: Vec<String> = Repositories
		.iter()
		.map(|Repository| Text_At(Repository, "id"))
		.filter(|Value| !Value.is_empty())
		.collect();

	let Root_URIs: Vec<String> = Repositories
		.iter()
		.map(|Repository| Normalize_Path(&Text_At(Repository, "rootURI")))
		.filter(|Value| !Value.is_empty())
		.collect();

	let Handles: Vec<String> = Repositories
		.iter()
		.map(|Repository| Text_At(Repository, "handle"))
		.filter(|Value| !Value.is_empty())
		.collect();

	let Handle_Keys: Vec<String> = Array_At(Observed, "handleKeys")
		.iter()
		.map(|Item| Item.as_str().unwrap_or("").to_string())
		.filter(|Value| !Value.is_empty())
		.collect();

	let Dom_Handles: Vec<String> = Array_At(Observed, "domHandleIds")
		.iter()
		.map(|Item| Item.as_str().unwrap_or("").to_string())
		.filter(|Value| !Value.is_empty())
		.collect();

	let mut Problems: Vec<String> = Vec::new();

	if Bool_At(Observed, "servicePresent") != Some(true) {
		Problems.push(String::from("SCM service missing"));
	}

	for (Name, Actual) in [
		("providerCount", Number_At(Observed, "providerCount")),
		(
			"providerCountContextKey",
			Number_At(Observed, "providerCountContextKey"),
		),
		("repositoryCount", Number_At(Observed, "repositoryCount")),
	] {
		if Actual != Some(1.0) {
			Problems.push(format!("{Name}={Actual:?} (expected 1)"));
		}
	}

	if Repositories.len() != 1 {
		Problems
			.push(format!("repositories={} (expected 1)", Repositories.len()));
	}

	if Provider_IDs.len() != 1 || Distinct_Count(&Provider_IDs) != 1 {
		Problems.push(format!(
			"distinct provider ids={} ({})",

			Distinct_Count(&Provider_IDs),

			Provider_IDs.join(", ")
		));
	}

	if Root_URIs.len() != 1 || Distinct_Count(&Root_URIs) != 1 {
		Problems
			.push(format!("distinct root URIs={}", Distinct_Count(&Root_URIs)));
	}

	if Handles.len() != 1 || Distinct_Count(&Handles) != 1 {
		Problems.push(format!(
			"provider handles={} ({})",

			Handles.len(),

			Handles.join(", ")
		));
	}

	if !Handle_Keys.is_empty() {
		if Handle_Keys.len() != 1 || Distinct_Count(&Handle_Keys) != 1 {
			Problems.push(format!(
				"handle keys={} ({})",

				Handle_Keys.len(),

				Handle_Keys.join(", ")
			));
		}

		for Handle in &Dom_Handles {
			if !Handle_Keys.contains(Handle) {
				Problems.push(format!("orphan DOM SCM handle `{Handle}`"));
			}
		}
	}

	if Distinct_Count(&Dom_Handles) != Dom_Handles.len() {
		Problems.push(format!(
			"duplicate DOM SCM handles: {}",

			Dom_Handles.join(", ")
		));
	}

	let Provider_Rows = Observed
		.get("document")
		.and_then(|Document| Number_At(Document, "providerRows"));

	if Provider_Rows != Some(1.0) {
		Problems.push(format!(
			"document.providerRows={Provider_Rows:?} (expected 1)"
		));
	}

	Finalize(
		Expected,

		json!({
			"domHandleIds": Dom_Handles,
			"handleKeys": Handle_Keys,
			"handles": Handles,
			"providerCount": Number_At(Observed, "providerCount"),
			"providerCountContextKey": Number_At(Observed, "providerCountContextKey"),
			"providerIds": Provider_IDs,
			"providerRows": Provider_Rows,
			"repositoryCount": Number_At(Observed, "repositoryCount"),
			"rootUris": Root_URIs,
		}),

		Problems,
	)
}

fn Evaluate_SCM_Rows_Match_Git(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,

	Git_Observation: &str,
) -> (Value, Value, bool, String) {

	let Git = match Named_Observation(Observations, Git_Observation) {
		Ok(Value) => Value,

		Err(Message) => {
			return (
				json!({"rows": "exact multiset of basename|state"}),

				Value::Null,

				false,

				Message,
			);
		},
	};

	let mut Expected_Rows: Vec<String> = Vec::new();

	let Porcelain = Array_At(Git, "porcelain");

	for Entry in &Porcelain {
		let Path = Text_At(Entry, "path");

		let Index = Text_At(Entry, "indexStatus");

		let Worktree = Text_At(Entry, "worktreeStatus");

		let State = if Index == "?" && Worktree == "?" {
			"untracked"
		} else if !Index.is_empty() && Index != " " && Index != "?" {
			"staged"
		} else if matches!(Worktree.as_str(), "M" | "D" | "R" | "T" | "A") {
			"modified"
		} else {
			"other"
		};

		Expected_Rows
			.push(format!("{}|{State}", Basename(&Path).to_lowercase()));
	}

	Expected_Rows.sort();

	let Expected = json!({"rows": Expected_Rows});

	let SCM = match Named_Observation(Observations, Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Document = SCM.get("document").cloned().unwrap_or(Value::Null);

	let mut Actual_Rows: Vec<String> = Vec::new();

	let Rows = Array_At(&Document, "rows");

	for Row in &Rows {
		let Group = Bool_At(Row, "groupLike").unwrap_or(false);

		let Name = Text_At(Row, "name");

		if Group
			|| (!Bool_At(Row, "hasResource").unwrap_or(false)
				&& Name.is_empty())

		{
			continue;
		}

		Actual_Rows.push(format!(
			"{}|{}",

			Name.to_lowercase(),

			SCM_Row_State(Row, &Name)
		));
	}

	Actual_Rows.sort();

	let mut Expected_Counts: BBTreeMap<String, usize> = BBTreeMap::new();

	for Row in &Expected_Rows {
		*Expected_Counts.entry(Row.clone()).or_default() += 1;
	}

	let mut Actual_Counts: BBTreeMap<String, usize> = BBTreeMap::new();

	for Row in &Actual_Rows {
		*Actual_Counts.entry(Row.clone()).or_default() += 1;
	}

	let mut Missing: Vec<String> = Vec::new();

	for (Row, Count) in &Expected_Counts {
		let Observed = Actual_Counts.get(Row).copied().unwrap_or(0);

		for _ in Observed..*Count {
			Missing.push(Row.clone());
		}
	}

	let mut Extra: Vec<String> = Vec::new();

	for (Row, Count) in &Actual_Counts {
		let Expected_Count = Expected_Counts.get(Row).copied().unwrap_or(0);

		for _ in Expected_Count..*Count {
			Extra.push(Row.clone());
		}
	}

	let Duplicates: Vec<String> = Actual_Counts
		.iter()
		.filter(|(_, Count)| **Count > 1)
		.map(|(Row, _)| Row.clone())
		.collect();

	let mut Problems: Vec<String> = Vec::new();

	if Expected_Rows.is_empty() {
		Problems.push(String::from("git porcelain has no entries"));
	}

	if !Missing.is_empty() {
		Problems.push(format!("missing rows: {}", Missing.join(", ")));
	}

	if !Extra.is_empty() {
		Problems.push(format!("extra rows: {}", Extra.join(", ")));
	}

	if !Duplicates.is_empty() {
		Problems.push(format!("duplicate rows: {}", Duplicates.join(", ")));
	}

	Finalize(
		Expected,

		json!({
			"duplicates": Duplicates,
			"extra": Extra,
			"missing": Missing,
			"rows": Actual_Rows,
		}),

		Problems,
	)
}

fn Evaluate_Git_Round_Trip(
	Observations: &BBTreeMap<String, Value>,

	Stage_Observation: &str,

	Unstage_Observation: &str,

	Path: &str,

	Worktree_Status: &str,
) -> (Value, Value, bool, String) {

	let Expected = json!({
		"path": Path,
		"stagedInCachedPaths": true,
		"stagedIndexStatus": "non-empty and not space/?",
		"unstagedInCachedPaths": false,
		"unstagedIndexStatus": " ",
		"unstagedWorktreeStatus": Worktree_Status,
	});

	let Stage = match Named_Observation(Observations, Stage_Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Unstage = match Named_Observation(Observations, Unstage_Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Stage_Cached: Vec<String> = Array_At(Stage, "cachedPaths")
		.iter()
		.map(|Item| Item.as_str().unwrap_or("").to_string())
		.collect();

	let Unstage_Cached: Vec<String> = Array_At(Unstage, "cachedPaths")
		.iter()
		.map(|Item| Item.as_str().unwrap_or("").to_string())
		.collect();

	let Stage_Entry = Porcelain_Entry(Stage, Path);

	let Unstage_Entry = Porcelain_Entry(Unstage, Path);

	let Stage_Index = Stage_Entry.map(|Entry| Text_At(Entry, "indexStatus"));

	let Unstage_Index =
		Unstage_Entry.map(|Entry| Text_At(Entry, "indexStatus"));

	let Unstage_Worktree =
		Unstage_Entry.map(|Entry| Text_At(Entry, "worktreeStatus"));

	let mut Problems: Vec<String> = Vec::new();

	if !Stage_Cached.iter().any(|Item| Item == Path) {
		Problems.push(String::from("staged path missing from cachedPaths"));
	}

	match &Stage_Index {
		Some(Status) if Status != " " && Status != "?" => {},

		Other => {
			Problems.push(format!(
				"staged index status={Other:?} (expected non-empty index change)"
			))
		},
	}

	if Unstage_Cached.iter().any(|Item| Item == Path) {
		Problems
			.push(String::from("unstaged path still present in cachedPaths"));
	}

	match &Unstage_Index {
		Some(Status) if Status == " " => {},

		Other => {
			Problems.push(format!(
				"unstaged index status={Other:?} (expected space)"
			))
		},
	}

	if Unstage_Worktree.as_deref() != Some(Worktree_Status) {
		Problems.push(format!(
			"unstaged worktree status={Unstage_Worktree:?} (expected {Worktree_Status})"
		));
	}

	Finalize(
		Expected,

		json!({
			"stageCachedPaths": Stage_Cached,
			"stageIndexStatus": Stage_Index,
			"unstageCachedPaths": Unstage_Cached,
			"unstageIndexStatus": Unstage_Index,
			"unstageWorktreeStatus": Unstage_Worktree,
		}),

		Problems,
	)
}

fn Evaluate_Edit_Once(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,

	Marker: &str,

	Expected_Text: Option<&str>,

	Expected_Version_Delta: i64,
) -> (Value, Value, bool, String) {

	let Expected = json!({
		"expectedText": Expected_Text,
		"expectedVersionDelta": Expected_Version_Delta,
		"marker": Marker,
		"occurrences": 1,
		"settledStable": true,
	});

	let Observed = match Named_Observation(Observations, Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Before = Text_At(Observed, "beforeText");

	let After = Text_At(Observed, "afterText");

	let Settled = Text_At(Observed, "settledText");

	let Occurrences = Count_Occurrences(&After, Marker);

	let Before_Version = Number_At(Observed, "beforeVersionId");

	let After_Version = Number_At(Observed, "afterVersionId");

	let Settled_Version = Number_At(Observed, "settledVersionId");

	let mut Problems: Vec<String> = Vec::new();

	if After == Before {
		Problems.push(String::from("edit did not change the text"));
	}

	if Occurrences != 1 {
		Problems.push(format!("marker occurrences={Occurrences} (expected 1)"));
	}

	if Settled != After {
		Problems
			.push(String::from("settled text differs from the immediate text"));
	}

	if let Some(Expected_Text) = Expected_Text {
		if After != Expected_Text || Settled != Expected_Text {
			Problems
				.push(format!("text `{After}` != expected `{Expected_Text}`"));
		}
	}

	match (Before_Version, After_Version) {
		(Some(Before_Value), Some(After_Value)) => {
			let Delta = After_Value - Before_Value;

			if Delta != Expected_Version_Delta as f64 {
				Problems.push(format!(
					"version delta={Delta} (expected {Expected_Version_Delta})"
				));
			}
		},

		_ => Problems.push(String::from("version ids are missing")),
	}

	if Settled_Version != After_Version {
		Problems.push(String::from(
			"settled version differs from the immediate version",
		));
	}

	Finalize(
		Expected,

		json!({
			"afterLength": After.len(),
			"afterText": After,
			"afterVersionId": After_Version,
			"beforeLength": Before.len(),
			"beforeVersionId": Before_Version,
			"markerOccurrences": Occurrences,
			"settledText": Settled,
			"settledVersionId": Settled_Version,
		}),

		Problems,
	)
}

fn Evaluate_Format_Once(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,

	Expected_Text: &str,
) -> (Value, Value, bool, String) {

	let Expected = json!({
		"changed": true,
		"expectedText": Expected_Text,
		"secondFormatNoVersionBump": true,
		"secondFormatStable": true,
	});

	let Observed = match Named_Observation(Observations, Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Before = Text_At(Observed, "beforeText");

	let Formatted = Text_At(Observed, "formattedText");

	let Second = Text_At(Observed, "secondFormattedText");

	let Before_Version = Number_At(Observed, "beforeVersionId");

	let After_Version = Number_At(Observed, "afterVersionId");

	let Second_Version = Number_At(Observed, "secondAfterVersionId");

	let mut Problems: Vec<String> = Vec::new();

	if Formatted == Before {
		Problems.push(String::from("format did not change the text"));
	}

	if Formatted != Expected_Text {
		Problems.push(format!(
			"formatted text `{Formatted}` != expected `{Expected_Text}`"
		));
	}

	if Second != Formatted {
		Problems.push(String::from("second format changed the text"));
	}

	match (Before_Version, After_Version) {
		(Some(Before_Value), Some(After_Value))

			if After_Value > Before_Value => {},

		_ => {
			Problems
				.push(String::from("format did not advance the model version"))
		},
	}

	if Second_Version != After_Version {
		Problems.push(String::from("second format advanced the model version"));
	}

	if let Some(Count) = Number_At(Observed, "prettierStatusItemCount") {
		if Count != 1.0 {
			Problems
				.push(format!("prettierStatusItemCount={Count} (expected 1)"));
		}
	}

	Finalize(
		Expected,

		json!({
			"afterVersionId": After_Version,
			"beforeText": Before,
			"beforeVersionId": Before_Version,
			"formattedText": Formatted,
			"secondAfterVersionId": Second_Version,
			"secondFormattedText": Second,
		}),

		Problems,
	)
}

fn Evaluate_Toast_Once(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,

	Message_Contains: &str,
) -> (Value, Value, bool, String) {

	let Expected = json!({
		"ledgerCount": 1,
		"matchingToasts": 1,
		"messageContains": Message_Contains,
	});

	let Observed = match Named_Observation(Observations, Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Toasts = Array_At(Observed, "toasts");

	let Matching = Toasts
		.iter()
		.filter(|Toast| Text_At(Toast, "text").contains(Message_Contains))
		.count();

	let Ledger = Ledger_Count(Observed.get("ledger"), None);

	let mut Problems: Vec<String> = Vec::new();

	if Matching != 1 {
		Problems.push(format!("matching toasts={Matching} (expected 1)"));
	}

	if Ledger != Some(1) {
		Problems.push(format!("ledger count={Ledger:?} (expected 1)"));
	}

	Finalize(
		Expected,

		json!({
			"ledgerCount": Ledger,
			"matchingToasts": Matching,
			"toastCount": Toasts.len(),
		}),

		Problems,
	)
}

fn Evaluate_Dialog_Once(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,

	Title_Contains: &str,
) -> (Value, Value, bool, String) {

	let Expected = json!({
		"dialogCount": 1,
		"ledgerCount": 1,
		"matchingDialogs": 1,
		"titleContains": Title_Contains,
	});

	let Observed = match Named_Observation(Observations, Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Dialogs = Array_At(Observed, "dialogs");

	let Matching = Dialogs
		.iter()
		.filter(|Dialog| {
			Text_At(Dialog, "title").contains(Title_Contains)

				|| Text_At(Dialog, "text").contains(Title_Contains)
		})
		.count();

	let Count = Number_At(Observed, "dialogCount");

	let Ledger = Ledger_Count(Observed.get("ledger"), None);

	let mut Problems: Vec<String> = Vec::new();

	if Count != Some(1.0) {
		Problems.push(format!("dialogCount={Count:?} (expected 1)"));
	}

	if Matching != 1 {
		Problems.push(format!("matching dialogs={Matching} (expected 1)"));
	}

	if Ledger != Some(1) {
		Problems.push(format!("ledger count={Ledger:?} (expected 1)"));
	}

	Finalize(
		Expected,

		json!({
			"dialogCount": Count,
			"dialogs": Dialogs.len(),
			"ledgerCount": Ledger,
			"matchingDialogs": Matching,
		}),

		Problems,
	)
}

fn Evaluate_Command_Once(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,

	Command_ID: &str,
) -> (Value, Value, bool, String) {

	let Expected = json!({
		"commandId": Command_ID,
		"executionCount": 1,
		"registered": true,
	});

	let Observed = match Named_Observation(Observations, Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Registered: Vec<String> = Array_At(Observed, "registeredCommands")
		.iter()
		.map(|Item| Item.as_str().unwrap_or("").to_string())
		.collect();

	let Ledger = Ledger_Count(Observed.get("ledger"), Some(Command_ID));

	let mut Problems: Vec<String> = Vec::new();

	if !Registered.iter().any(|Item| Item == Command_ID) {
		Problems.push(format!("command `{Command_ID}` is not registered"));
	}

	if Ledger != Some(1) {
		Problems
			.push(format!("command execution count={Ledger:?} (expected 1)"));
	}

	Finalize(
		Expected,

		json!({
			"executionCount": Ledger,
			"registered": Registered.iter().any(|Item| Item == Command_ID),
		}),

		Problems,
	)
}

fn Effect_Kind_Valid(Kind: &str) -> bool {

	matches!(
		Kind,

		"CommandExecuted"
			| "Dialog"
			| "EditApplied"
			| "FileStaged"
			| "ProviderRegistered"
			| "Toast"
			| "WorkspaceEdit"
	)
}

fn Effect_Count(Entry: &Value) -> Option<usize> {

	match Entry.get("count") {
		None | Some(Value::Null) => Some(1),

		Some(Value::Number(Number)) => {
			Number.as_u64().and_then(|Value| usize::try_from(Value).ok())
		},

		Some(_) => None,
	}
}

fn Effect_Entries(Value: &Value) -> Option<Vec<&Value>> {

	if let Some(Items) = Value.as_array() {
		return Some(Items.iter().collect());
	}

	if let Some(Items) = Value.get("entries").and_then(Value::as_array) {
		return Some(Items.iter().collect());
	}

	if let Some(Inner) = Value.get("value") {
		if let Some(Items) = Inner.as_array() {
			return Some(Items.iter().collect());
		}

		if let Some(Items) = Inner.get("entries").and_then(Value::as_array) {
			return Some(Items.iter().collect());
		}
	}

	None
}

fn Evaluate_Effect_Once(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,

	Effect_Kind: &str,

	Request_ID: Option<&str>,

	Correlation_ID: Option<&str>,

	Object_ID: Option<&str>,

	Handle: Option<&str>,

	Expected_Count: usize,
) -> (Value, Value, bool, String) {

	let Expected = json!({
		"correlationId": Correlation_ID,
		"effectKind": Effect_Kind,
		"expectedCount": Expected_Count,
		"handle": Handle,
		"matchingEntries": 1,
		"objectId": Object_ID,
		"requestId": Request_ID,
		"totalCount": Expected_Count,
	});

	let Observed = match Named_Observation(Observations, Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	if Bool_At(Observed, "present") == Some(false)

		|| Bool_At(Observed, "ok") == Some(false)

	{
		return (
			Expected,

			Value::Null,

			false,

			String::from("effects ledger is missing or unreadable"),
		);
	}

	let Some(Entries) = Effect_Entries(Observed) else {
		return (
			Expected,

			Value::Null,

			false,

			String::from("effects observation has no entries array"),
		);
	};

	let Matches_Text = |Entry: &Value, Key: &str, Filter: &str| {
		let Text = Text_At(Entry, Key);

		!Text.is_empty() && Text == Filter
	};

	let mut Matching: Vec<&Value> = Vec::new();

	let mut Total_Count: usize = 0;

	let mut Invalid_Counts: usize = 0;

	for Entry in Entries {
		if Text_At(Entry, "kind") != Effect_Kind {
			continue;
		}

		if let Some(Filter) = Request_ID {
			if !Matches_Text(Entry, "requestId", Filter)

				&& !Matches_Text(Entry, "correlationId", Filter)

			{
				continue;
			}
		}

		if let Some(Filter) = Correlation_ID {
			if !Matches_Text(Entry, "correlationId", Filter)

				&& !Matches_Text(Entry, "requestId", Filter)

			{
				continue;
			}
		}

		if let Some(Filter) = Object_ID {
			if !Matches_Text(Entry, "id", Filter)

				&& !Matches_Text(Entry, "objectId", Filter)

			{
				continue;
			}
		}

		if let Some(Filter) = Handle {
			if !Matches_Text(Entry, "handle", Filter) {
				continue;
			}
		}

		Matching.push(Entry);

		match Effect_Count(Entry) {
			Some(Count) => Total_Count += Count,

			None => Invalid_Counts += 1,
		}
	}

	let mut Problems: Vec<String> = Vec::new();

	if Matching.len() != 1 {
		Problems.push(format!(
			"effect `{Effect_Kind}` matching entries={} (expected 1)",

			Matching.len()
		));
	}

	if Invalid_Counts > 0 {
		Problems.push(format!(
			"effect `{Effect_Kind}` has {Invalid_Counts} invalid counter(s)"
		));
	}

	if Total_Count != Expected_Count {
		Problems.push(format!(
			"effect `{Effect_Kind}` total count={Total_Count} (expected {Expected_Count})"
		));
	}

	Finalize(
		Expected,

		json!({
			"entries": Matching,
			"invalidCounts": Invalid_Counts,
			"matchingEntries": Matching.len(),
			"totalCount": Total_Count,
		}),

		Problems,
	)
}

fn Evaluate_Effect_Counters(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,
) -> (Value, Value, bool, String) {

	let Expected = json!({
		"closedKinds": "CommandExecuted, Dialog, EditApplied, FileStaged, ProviderRegistered, Toast, WorkspaceEdit",
		"countPerTarget": 1,
		"duplicateTargets": [],
		"nonUnitCounters": [],
		"unknownKinds": [],
	});

	let Observed = match Named_Observation(Observations, Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	if Bool_At(Observed, "present") == Some(false)

		|| Bool_At(Observed, "ok") == Some(false)

	{
		return (
			Expected,

			Value::Null,

			false,

			String::from("effects ledger is missing or unreadable"),
		);
	}

	let Some(Entries) = Effect_Entries(Observed) else {
		return (
			Expected,

			Value::Null,

			false,

			String::from("effects observation has no entries array"),
		);
	};

	let mut Totals: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Unknown_Kinds: Vec<String> = Vec::new();

	let mut Non_Unit_Counters: Vec<String> = Vec::new();

	let mut Invalid_Counters: usize = 0;

	let mut Missing_IDs: usize = 0;

	for Entry in &Entries {
		let Kind = Text_At(Entry, "kind");

		if !Effect_Kind_Valid(&Kind) {
			Unknown_Kinds.push(Kind.clone());
		}

		let ID = Text_At(Entry, "id");

		if ID.is_empty() {
			Missing_IDs += 1;
		}

		let Key = format!("{Kind}|{ID}");

		match Effect_Count(Entry) {
			Some(0) | None => {
				Invalid_Counters += 1;

				Totals.entry(Key).or_default();
			},

			Some(Count) => {
				if Count > 1 {
					Non_Unit_Counters.push(format!("{Key}={Count}"));
				}

				*Totals.entry(Key).or_default() += Count;
			},
		}
	}

	let Duplicates: Vec<String> = Totals
		.iter()
		.filter(|(_, Total)| **Total != 1)
		.map(|(Key, Total)| format!("{Key}={Total}"))
		.collect();

	let mut Problems: Vec<String> = Vec::new();

	if Entries.is_empty() {
		Problems.push(String::from("no effect entries observed"));
	}

	if !Unknown_Kinds.is_empty() {
		Problems.push(format!(
			"unknown effect kinds: {}",

			Unknown_Kinds.join(", ")
		));
	}

	if Invalid_Counters > 0 {
		Problems.push(format!(
			"{Invalid_Counters} effect counter(s) are not positive integers"
		));
	}

	if Missing_IDs > 0 {
		Problems.push(format!("{Missing_IDs} effect entry(s) have no id"));
	}

	if !Non_Unit_Counters.is_empty() {
		Problems.push(format!(
			"non-unit effect counters: {}",

			Non_Unit_Counters.join(", ")
		));
	}

	if !Duplicates.is_empty() {
		Problems.push(format!(
			"duplicate effect targets: {}",

			Duplicates.join(", ")
		));
	}

	Finalize(
		Expected,

		json!({
			"duplicateTargets": Duplicates,
			"entryCount": Entries.len(),
			"invalidCounters": Invalid_Counters,
			"missingIds": Missing_IDs,
			"nonUnitCounters": Non_Unit_Counters,
			"unknownKinds": Unknown_Kinds,
		}),

		Problems,
	)
}

fn Evaluate_Language_Providers(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,
) -> (Value, Value, bool, String) {

	let Expected = json!({
		"registries": "present, non-empty, unique keys/tuples, no anonymous key, one wildcard",
	});

	let Observed = match Named_Observation(Observations, Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Registries = match Observed.get("registries").and_then(Value::as_object)

	{
		Some(Map) => Map.clone(),

		None => {
			return (
				Expected,

				Value::Null,

				false,

				String::from(
					"language-providers observation has no registries",
				),
			);
		},
	};

	let mut Problems: Vec<String> = Vec::new();

	let mut Summary: serde_json::Map<String, Value> = serde_json::Map::new();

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
		let Registry = Registries.get(Name).cloned().unwrap_or(Value::Null);

		let Present = Bool_At(&Registry, "present").unwrap_or(false);

		let Entries = Array_At(&Registry, "entries");

		let Keys: Vec<String> = Array_At(&Registry, "providerKeys")
			.iter()
			.map(|Item| Item.as_str().unwrap_or("").to_string())
			.collect();

		let Tuples: Vec<String> = Array_At(&Registry, "selectorMethodKeys")
			.iter()
			.map(|Item| Item.as_str().unwrap_or("").to_string())
			.collect();

		let Wildcards = Entries
			.iter()
			.filter(|Entry| Text_At(Entry, "selector").contains('*'))
			.count();

		let Anonymous = Keys
			.iter()
			.filter(|Key| Key.starts_with("__anonymous_provider_"))
			.count();

		let mut Registry_Problems: Vec<String> = Vec::new();

		if !Present {
			Registry_Problems.push(String::from("registry missing"));
		}

		if Entries.is_empty() {
			Registry_Problems.push(String::from("no provider entries"));
		}

		if Keys.is_empty() {
			Registry_Problems.push(String::from("no provider keys"));
		}

		if !Duplicate_Values(&Keys).is_empty() {
			Registry_Problems.push(String::from("duplicate provider keys"));
		}

		if !Duplicate_Values(&Tuples).is_empty() {
			Registry_Problems
				.push(String::from("duplicate selector+method tuples"));
		}

		if Anonymous > 0 {
			Registry_Problems
				.push(format!("{Anonymous} anonymous provider key(s)"));
		}

		if !matches!(Name, "codeActionProvider" | "workspaceSymbolProvider")

			&& Wildcards != 1
		{
			Registry_Problems
				.push(format!("wildcard providers={Wildcards} (expected 1)"));
		}

		for Problem in &Registry_Problems {
			Problems.push(format!("{Name}: {Problem}"));
		}

		Summary.insert(
			Name.to_string(),

			json!({
				"anonymous": Anonymous,
				"entries": Entries.len(),
				"present": Present,
				"problems": Registry_Problems,
				"wildcards": Wildcards,
			}),
		);
	}

	Finalize(Expected, json!({"registries": Summary}), Problems)
}

fn Evaluate_Extension_Host_Clean(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,

	Require_Prettier_Activated: bool,
) -> (Value, Value, bool, String) {

	let Expected = json!({
		"analyzerErrorLineCount": 0,
		"documentRetrievalFailureCount": 0,
		"duplicateRegistrationCount": 0,
		"failedActivationCount": 0,
		"gitErrorLineCount": 0,
		"present": true,
		"prettierActivated": Require_Prettier_Activated,
		"prettierErrorLineCount": 0,
		"proposalViolationCount": 0,
		"providerFailedCount": 0,
		"relayTimeoutCount": 0,
		"segmentFound": true,
	});

	let Observed = match Named_Observation(Observations, Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let mut Problems: Vec<String> = Vec::new();

	if Bool_At(Observed, "present") != Some(true) {
		Problems.push(String::from("extension-host log missing"));
	}

	if Bool_At(Observed, "segmentFound") != Some(true) {
		Problems.push(String::from("extension-host run segment missing"));
	}

	for Field in [
		"failedActivationCount",

		"gitErrorLineCount",

		"prettierErrorLineCount",

		"proposalViolationCount",

		"duplicateRegistrationCount",

		"analyzerErrorLineCount",

		"relayTimeoutCount",

		"documentRetrievalFailureCount",

		"providerFailedCount",
	] {
		match Number_At(Observed, Field) {
			Some(Value) if Value == 0.0 => {},

			Other => Problems.push(format!("{Field}={Other:?} (expected 0)")),
		}
	}

	if Require_Prettier_Activated
		&& Bool_At(Observed, "prettierActivated") != Some(true)

	{
		Problems.push(String::from("Prettier extension was not activated"));
	}

	Finalize(
		Expected,

		json!({
			"analyzerErrorLineCount": Number_At(Observed, "analyzerErrorLineCount"),
			"documentRetrievalFailureCount": Number_At(Observed, "documentRetrievalFailureCount"),
			"duplicateRegistrationCount": Number_At(Observed, "duplicateRegistrationCount"),
			"failedActivationCount": Number_At(Observed, "failedActivationCount"),
			"gitErrorLineCount": Number_At(Observed, "gitErrorLineCount"),
			"present": Bool_At(Observed, "present"),
			"prettierActivated": Bool_At(Observed, "prettierActivated"),
			"prettierErrorLineCount": Number_At(Observed, "prettierErrorLineCount"),
			"proposalViolationCount": Number_At(Observed, "proposalViolationCount"),
			"providerFailedCount": Number_At(Observed, "providerFailedCount"),
			"relayTimeoutCount": Number_At(Observed, "relayTimeoutCount"),
			"segmentFound": Bool_At(Observed, "segmentFound"),
		}),

		Problems,
	)
}

fn Evaluate_Package_Binding(
	Observations: &BBTreeMap<String, Value>,

	Package_Observation: &str,

	Extension_Observation: &str,

	Planned_Observation: &str,

	Expected_SHA256: Option<&str>,

	Expected_PID: Option<u32>,

	Expected_Extension_Root: Option<&str>,

	Require_Prettier: bool,

	Require_Launch: bool,
) -> (Value, Value, bool, String) {

	let Expected = json!({
		"executableExists": true,
		"executableSHA256": "recorded and matches declared/expected",
		"expectedExtensionRoot": Expected_Extension_Root,
		"expectedPID": Expected_PID,
		"expectedSHA256": Expected_SHA256,
		"requireLaunch": Require_Launch,
		"requirePrettier": Require_Prettier,
	});

	let Package = match Named_Observation(Observations, Package_Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Extensions =
		match Named_Observation(Observations, Extension_Observation) {
			Ok(Value) => Value,

			Err(Message) => return (Expected, Value::Null, false, Message),
		};

	let mut Problems: Vec<String> = Vec::new();

	if Bool_At(Package, "executableExists") != Some(true) {
		Problems.push(String::from("Mountain.exe missing"));
	}

	let Actual_SHA = Text_At(Package, "executableSHA256");

	if Actual_SHA.is_empty() {
		Problems.push(String::from("executableSHA256 missing"));
	}

	let Declared = Package
		.get("build")
		.and_then(|Build| Build.get("declaredExecutableSHA256"))
		.and_then(Value::as_str)
		.unwrap_or("");

	if !Declared.is_empty() && !Actual_SHA.eq_ignore_ascii_case(Declared) {
		Problems.push(format!(
			"declared SHA-256 `{Declared}` != actual `{Actual_SHA}`"
		));
	}

	if let Some(Expected_Hash) = Expected_SHA256 {
		if !Actual_SHA.eq_ignore_ascii_case(Expected_Hash) {
			Problems.push(format!(
				"expected SHA-256 `{Expected_Hash}` != actual `{Actual_SHA}`"
			));
		}
	}

	if Require_Launch && Bool_At(Package, "launchExecuted") != Some(true) {
		Problems.push(String::from(
			"launchExecuted=false cannot satisfy a required launch",
		));
	}

	if let Some(Expected) = Expected_PID {
		let Observed = Package
			.get("processID")
			.and_then(Value::as_u64)
			.or_else(|| Package.get("processId").and_then(Value::as_u64))
			.map(|Value| Value as u32);

		if Observed != Some(Expected) {
			Problems
				.push(format!("process id={Observed:?} (expected {Expected})"));
		}
	}

	if Bool_At(Extensions, "exists") != Some(true) {
		Problems.push(String::from("extension directory missing"));
	}

	let Prettier_Valid =
		Bool_At(Extensions, "prettierExtensionValid").unwrap_or(false);

	if Require_Prettier && !Prettier_Valid {
		Problems.push(String::from(
			"real Prettier extension manifest is missing or invalid",
		));
	}

	if let Some(Expected_Root) = Expected_Extension_Root {
		let Actual_Root = Text_At(Extensions, "directory");

		let Planned_Root = Observations
			.get(Planned_Observation)
			.map(|Planned| Text_At(Planned, "effectiveExtensionRoot"))
			.unwrap_or_default();

		if !(Normalize_Path(Expected_Root) == Normalize_Path(&Actual_Root)
			|| (!Planned_Root.is_empty()
				&& Normalize_Path(Expected_Root)
					== Normalize_Path(&Planned_Root)))

		{
			Problems.push(format!(
				"extension root `{Actual_Root}`/`{Planned_Root}` != expected `{Expected_Root}`"
			));
		}
	}

	Finalize(
		Expected,

		json!({
			"declaredExecutableSHA256": if Declared.is_empty() { Value::Null } else { Value::String(Declared.to_string()) },
			"executableSHA256": if Actual_SHA.is_empty() { Value::Null } else { Value::String(Actual_SHA.clone()) },
			"extensionDirectory": Text_At(Extensions, "directory"),
			"launchExecuted": Bool_At(Package, "launchExecuted"),
			"prettierExtensionPresent": Bool_At(Extensions, "prettierExtensionPresent"),
			"prettierExtensionValid": Prettier_Valid,
			"prettierExtensionVersion": Extensions.get("prettierExtensionVersion").cloned().unwrap_or(Value::Null),
		}),

		Problems,
	)
}

fn Finalize(
	Expected: Value,

	Actual: Value,

	Problems: Vec<String>,
) -> (Value, Value, bool, String) {

	let Pass = Problems.is_empty();

	let Message = if Pass {
		String::from("invariant passed")
	} else {
		Problems.join("; ")
	};

	(Expected, Actual, Pass, Message)
}

fn Named_Observation<'A>(
	Observations: &'A BBTreeMap<String, Value>,

	Name: &str,
) -> Result<&'A Value, String> {

	if let Some(Value) = Observations.get(Name) {
		return Ok(Value);
	}

	if Name != "actual" {
		if let Some(Value) =
			Observations.get("actual").and_then(|Actual| Actual.get(Name))

		{
			return Ok(Value);
		}
	}

	Err(format!("observation `{Name}` was not captured"))
}

fn Text_At(Value: &Value, Key: &str) -> String {

	Value.get(Key).and_then(Value::as_str).unwrap_or("").to_string()
}

fn Number_At(Value: &Value, Key: &str) -> Option<f64> {

	Value.get(Key).and_then(Value::as_f64)
}

fn Bool_At(Value: &Value, Key: &str) -> Option<bool> {

	Value.get(Key).and_then(Value::as_bool)
}

fn Array_At<'A>(Value: &'A Value, Key: &str) -> Vec<&'A Value> {

	Value
		.get(Key)
		.and_then(Value::as_array)
		.map(|Items| Items.iter().collect())
		.unwrap_or_default()
}

fn Normalize_Whitespace(Text: &str) -> String {

	Text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn Normalize_Path(Text: &str) -> String {

	Text.trim().replace('\\', "/").trim_end_matches('/').to_ascii_lowercase()
}

fn Count_Occurrences(Haystack: &str, Needle: &str) -> usize {

	if Needle.is_empty() {
		return 0;
	}

	Haystack.match_indices(Needle).count()
}

fn Basename(Text: &str) -> String {

	Text.replace('\\', "/").rsplit('/').next().unwrap_or("").to_string()
}

fn Distinct_Count(Values: &[String]) -> usize {

	let mut Set: BBTreeSet<String> = BBTreeSet::new();

	for Value in Values {
		Set.insert(Value.clone());
	}

	Set.len()
}

fn Duplicate_Values(Values: &[String]) -> Vec<String> {

	let mut Counts: BBTreeMap<String, usize> = BBTreeMap::new();

	for Value in Values {
		if !Value.is_empty() {
			*Counts.entry(Value.clone()).or_insert(0) += 1;
		}
	}

	Counts
		.into_iter()
		.filter(|(_, Count)| *Count > 1)
		.map(|(Value, _)| Value)
		.collect()
}

fn SCM_Row_State(Row: &Value, Name: &str) -> &'static str {

	let mut Identity = format!(
		"{} {} {}",

		Text_At(Row, "tooltip"),

		Text_At(Row, "ariaLabel"),

		Text_At(Row, "text")
	);

	if !Name.is_empty() {
		Identity = Identity.replace(Name, " ");
	}

	let Lower = Identity.to_lowercase();

	if Lower.contains("untracked") {
		"untracked"
	} else if Lower.contains("index added")

		|| Lower.contains("index modified")

		|| Lower.contains("index deleted")

		|| Lower.contains("index renamed")

		|| Lower.contains("index copied")

		|| Lower.contains("staged")

	{
		"staged"
	} else if Lower.contains("modified")

		|| Lower.contains("deleted")

		|| Lower.contains("renamed")

		|| Lower.contains("conflict")

	{
		"modified"
	} else {
		"other"
	}
}

fn Porcelain_Entry<'A>(
	Observation: &'A Value,

	Path: &str,
) -> Option<&'A Value> {

	Observation.get("porcelain").and_then(Value::as_array).and_then(|Items| {
		Items.iter().find(|Entry| Text_At(Entry, "path") == Path)
	})
}

fn Ledger_Entry_Matches(Item: &Value, Filter: &str) -> bool {

	if let Some(Text) = Item.as_str() {
		return Text == Filter;
	}

	for Key in ["command", "id", "commandId"] {
		if let Some(Value::String(Text)) = Item.get(Key) {
			if Text.as_str() == Filter {
				return true;
			}
		}
	}

	Text_At(Item, "text").contains(Filter)

		|| Text_At(Item, "message").contains(Filter)
}

fn Ledger_Count(Ledger: Option<&Value>, Filter: Option<&str>) -> Option<usize> {

	let Ledger = Ledger?;

	match Ledger {
		Value::Null => None,

		Value::Array(Items) => {
			if let Some(Filter) = Filter {
				Some(
					Items
						.iter()
						.filter(|Item| Ledger_Entry_Matches(Item, Filter))
						.count(),
				)
			} else {
				Some(Items.len())
			}
		},

		Value::Object(Map) => {
			for Key in ["executions", "entries", "items", "records"] {
				if let Some(Value::Array(Items)) = Map.get(Key) {
					return Some(match Filter {
						Some(Filter) => {
							Items
								.iter()
								.filter(|Item| {
									Ledger_Entry_Matches(Item, Filter)
								})
								.count()
						},

						None => Items.len(),
					});
				}
			}

			if let Some(Filter) = Filter {
				for Key in ["command", "id", "commandId"] {
					if let Some(Value::String(Text)) = Map.get(Key) {
						return Some(if Text.as_str() == Filter {
							1
						} else {
							0
						});
					}
				}

				if let Some(Value::Number(Count)) = Map.get(Filter) {
					return Count.as_u64().map(|Value| Value as usize);
				}

				return None;
			}

			for Key in ["count", "requestCount", "total"] {
				if let Some(Value::Number(Count)) = Map.get(Key) {
					return Count.as_u64().map(|Value| Value as usize);
				}
			}

			if Map.contains_key("requestId")

				|| Map.contains_key("title")

				|| Map.contains_key("message")

				|| Map.contains_key("command")

			{
				return Some(1);
			}

			None
		},

		_ => None,
	}
}

fn Require_Text(Kind: &str, Field: &str, Text: &str) -> Result<(), String> {

	if Text.trim().is_empty() {
		return Err(format!("invariant {Kind} needs a {Field}"));
	}

	Ok(())
}

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde::{Deserialize, Serialize};

use serde_json::{Value, json};

use super::Assertion::{Evidence, OUTCOME_SCHEMA, Outcome, Outcome_Summary};

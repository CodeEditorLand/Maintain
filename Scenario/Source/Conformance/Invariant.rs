//! # Scenario::Conformance::Invariant: the closed set of shared outcome invariants
//!
//! ## Contract
//!
//! - `Enum`: the closed typed invariant vocabulary shared with the packaged
//!   verification harness; every variant carries its serde `kind` tag and
//!   optional stable `id`.
//! - `Kind` returns the wire spelling, `Identifier` the stable declared id
//!   and `Validate` refuses a malformed rule before the scenario runs.
//! - `Parse_List` parses one JSON array or object of invariants and validates
//!   every rule; `Fallback` owns the serde field defaults; `Schema` is
//!   the invariant vocabulary schema id.
//!
//! ## Limits
//!
//! - Pure value vocabulary and validation; evaluation lives in `Rule` and
//!   `Outcome`.

/// One typed outcome invariant over named observations.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum Enum {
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
		#[serde(rename = "requireVisible", default = "Fallback::True::Fn")]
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
			default = "Fallback::Worktree_Status::Fn"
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
		#[serde(rename = "observation", default = "Fallback::Actual::Fn")]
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
			default = "Fallback::Version_Delta::Fn"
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
		#[serde(rename = "observation", default = "Fallback::Actual::Fn")]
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
			default = "Fallback::Effects_Observation::Fn"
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
		#[serde(rename = "expectedCount", default = "Fallback::Expected_Count::Fn")]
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
			default = "Fallback::Effects_Observation::Fn"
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
		#[serde(rename = "requirePrettierActivated", default = "Fallback::True::Fn")]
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
			default = "Fallback::Package_Observation::Fn"
		)]
		Package_Observation: String,

		/// Extension directory observation name (default `extension`).
		#[serde(
			rename = "extensionObservation",
			default = "Fallback::Extension_Observation::Fn"
		)]
		Extension_Observation: String,

		/// Planned run observation name (default `planned-run`).
		#[serde(
			rename = "plannedObservation",
			default = "Fallback::Planned_Observation::Fn"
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
		#[serde(rename = "requirePrettier", default = "Fallback::True::Fn")]
		Require_Prettier: bool,

		/// Whether a real launch must have been executed (attach-only reports
		/// carry `launchExecuted: false` and fail this check).
		#[serde(rename = "requireLaunch", default)]
		Require_Launch: bool,
	},
}

pub mod Fallback;

pub mod Identifier;

pub mod Kind;

pub mod Parse_List;

pub mod Require_Text;

pub mod Schema;

pub mod Validate;

use serde::{Deserialize, Serialize};

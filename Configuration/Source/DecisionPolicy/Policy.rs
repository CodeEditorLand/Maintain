//! # DecisionPolicy::Policy: the non-inferable Land exceptions only
//!
//! ## Contract
//!
//! - `Operation_Classes`: the only authored table in this domain. Timeout and
//!   retry intervals are Land operation-class policy, not derivable from
//!   upstream VS Code facts or FeatureCore, so each row is an explicit
//!   exception carrying the class, timeout/retry milliseconds and the literal
//!   sites it replaces. `Timeout_Milliseconds` is 0 when the class has no
//!   timeout and only a retry interval; `Retry_Milliseconds` is 0 when the
//!   class has no retry interval.
//! - RPC ownership, feature/capability/profile defaults and channel strings are
//!   NOT authored here: they have generated owners (`MainThreadProtocol.ts`,
//!   `FeatureCore.json`, `channels.json`). Do not add a method list, channel
//!   list, feature table or ownership boolean to this file.
//!
//! ## Limits
//!
//! - Adding a row here is a product-policy decision; a consumer that needs a
//!   new timeout must extend this table and read it through the generated
//!   lookup, never keep a local literal.

use super::Model::Decision;

/// One authored operation-class timeout/retry policy exception.
#[derive(Clone, Copy, Debug)]
pub struct Operation_Class {
	/// Operation class key, e.g. `Rpc.Request`.
	pub Class:&'static str,

	/// Timeout in milliseconds (0 = no timeout).
	pub Timeout_Milliseconds:u64,

	/// Retry/backoff interval in milliseconds (0 = no retry interval).
	pub Retry_Milliseconds:u64,

	/// Why the class holds and which literals it replaces.
	pub Reason:&'static str,
}

/// Authored Land operation-class policy. Every timeout or retry literal a
/// consumer needs must resolve to one of these rows by class.
pub const Operation_Classes:&[Operation_Class] = &[
	Operation_Class {
		Class:"Rpc.Request",
		Timeout_Milliseconds:15_000,
		Retry_Milliseconds:0,
		Reason:"UI request relay timeout; replaces InstallUIRequests.ts and InstallTests.ts literals",
	},
	Operation_Class {
		Class:"Rpc.Notification",
		Timeout_Milliseconds:5_000,
		Retry_Milliseconds:0,
		Reason:"Notification relay timeout; replaces RelayNotificationToMountain.ts literal",
	},
	Operation_Class {
		Class:"Rpc.EditorFlow.ResolveEditorIDForURI",
		Timeout_Milliseconds:4_000,
		Retry_Milliseconds:0,
		Reason:"Editor identifier resolution timeout; replaces ResolveEditorIDForURI.ts default",
	},
	Operation_Class {
		Class:"Rpc.ReactorBestEffort.Backoff",
		Timeout_Milliseconds:0,
		Retry_Milliseconds:25,
		Reason:"Best-effort reactor backoff; replaces ReactorBestEffort/Config.rs constant",
	},
	Operation_Class {
		Class:"Boot.ServiceReadiness",
		Timeout_Milliseconds:5_000,
		Retry_Milliseconds:0,
		Reason:"Service readiness wait budget; replaces Sky WaitForServices/WaitForHostInvoke/WaitForTauriInvoke defaults",
	},
	Operation_Class {
		Class:"Bridge.ServiceReadiness.Retry",
		Timeout_Milliseconds:0,
		Retry_Milliseconds:500,
		Reason:"Service readiness poll interval; replaces InstallTaskService.ts retry literal",
	},
	Operation_Class {
		Class:"Bridge.WiringRetry",
		Timeout_Milliseconds:0,
		Retry_Milliseconds:250,
		Reason:"Sky bridge wiring retry delay; replaces InstallSkyBridge.ts literal",
	},
	Operation_Class {
		Class:"ProblemMatcher.Ready",
		Timeout_Milliseconds:1_500,
		Retry_Milliseconds:0,
		Reason:"Problem matcher readiness timeout; replaces InstallTaskService.ts literal",
	},
	Operation_Class {
		Class:"Storage.Flush",
		Timeout_Milliseconds:1_500,
		Retry_Milliseconds:0,
		Reason:"Storage flush timeout; replaces Cocoon Main.ts literal",
	},
	Operation_Class {
		Class:"Search.CancelPoll",
		Timeout_Milliseconds:25,
		Retry_Milliseconds:0,
		Reason:"Search cancellation poll interval; replaces SearchLane.rs constant",
	},
	Operation_Class {
		Class:"Telemetry.RetryBase",
		Timeout_Milliseconds:0,
		Retry_Milliseconds:100,
		Reason:"OTLP retry base delay; replaces CaptureSpan.ts literal",
	},
	Operation_Class {
		Class:"Telemetry.RetryCap",
		Timeout_Milliseconds:0,
		Retry_Milliseconds:2_000,
		Reason:"OTLP retry cap delay; replaces CaptureSpan.ts literal",
	},
	Operation_Class {
		Class:"DebugREPL.Eval",
		Timeout_Milliseconds:5_000,
		Retry_Milliseconds:0,
		Reason:"DebugREPL eval form timeout; replaces Forms/Eval.rs literal",
	},
	Operation_Class {
		Class:"DebugREPL.Call",
		Timeout_Milliseconds:30_000,
		Retry_Milliseconds:0,
		Reason:"DebugREPL call form timeout; replaces Forms/Call.rs literal",
	},
	Operation_Class {
		Class:"DebugREPL.UI",
		Timeout_Milliseconds:15_000,
		Retry_Milliseconds:0,
		Reason:"DebugREPL UI form timeout; replaces Forms/UI.rs literal",
	},
	Operation_Class {
		Class:"DebugREPL.Snapshot",
		Timeout_Milliseconds:5_000,
		Retry_Milliseconds:0,
		Reason:"DebugREPL snapshot form timeout; replaces Snapshot/Commands.rs and Snapshot/Icons.rs literals",
	},
	Operation_Class {
		Class:"DebugREPL.Snapshot.Documents",
		Timeout_Milliseconds:2_000,
		Retry_Milliseconds:0,
		Reason:"DebugREPL document snapshot timeout; replaces Snapshot/Documents.rs literal",
	},
];

/// Build the authored operation-class decision rows.
pub fn Operation_Class_Decisions() -> Vec<Decision> {
	let mut Out:Vec<Decision> = Vec::new();

	for Each in Operation_Classes {
		Out.push(Decision {
			Kind:String::from("OperationClass"),

			Key:Each.Class.to_string(),

			Value:format!(
				"TimeoutMs={};RetryMs={}",
				Each.Timeout_Milliseconds, Each.Retry_Milliseconds
			),

			Reason:Each.Reason.to_string(),

			Provenance:String::from(
				"Maintain.DecisionPolicy.Policy#Operation_Classes",
			),
		});
	}

	Out
}

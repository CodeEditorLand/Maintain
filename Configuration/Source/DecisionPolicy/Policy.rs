//! # DecisionPolicy::Policy: the one authored Land decision overlay
//!
//! ## Contract
//!
//! - `Stock_Channels`: MainThread channels whose registration/unregistration
//!   and change methods the stock renderer owns. Everything else is derived by
//!   `Classify_Rpc_Owner` from the upstream method name and channel; no method
//!   list is copied here.
//! - `Split_Methods`: explicit transitional dual-path methods (request/result
//!   or awaited registration) that must stay `Split` until a renderer-reply
//!   wait exists. A method not matched by any rule is `Unclassified` with
//!   `Classified = false`; the strict gate rejects it.
//! - `Operation_Classes`: Land operation-class timeout/retry policy, replacing
//!   scattered per-site literals. `Timeout_Milliseconds` is 0 when the class
//!   has no timeout and only a retry interval; `Retry_Milliseconds` is 0 when
//!   the class has no retry interval.
//!
//! ## Limits
//!
//! - This file is the only authored decision table; the artifact is derived
//!   from it plus the Rest protocol facts and FeatureCore. Do not add a second
//!   copy of a method name, channel list or timeout literal in a consumer.

use super::Model::Decision;

/// MainThread channels whose registration/unregistration/change methods are
/// owned by the stock renderer (first audited batch).
pub const Stock_Channels:&[&str] = &[
	"MainThreadLanguageFeatures",
	"MainThreadDiagnostics",
	"MainThreadDecorations",
];

/// Explicit transitional `Split` methods (base name without the leading `$`).
pub const Split_Methods:&[&str] = &[
	"executeCommand",
	"tryApplyEdits",
	"register",
	"update",
	"setLanguageConfiguration",
	"resolvePasteFileData",
];

/// One authored operation-class timeout/retry policy row.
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

/// Strip one leading `$` from an ext-host wire method name.
pub fn Base_Method(Method:&str) -> &str {
	Method.strip_prefix('$').unwrap_or(Method)
}

/// Classify one MainThread RPC method into a typed ownership decision.
///
/// Returns `(Owner, Reason, Rule, Classified)`. `Rule` names the policy rule
/// that fired so the provenance can name it.
pub fn Classify_Rpc_Owner(
	Channel:&str,

	Method:&str,
) -> (&'static str, String, &'static str, bool) {
	let Base = Base_Method(Method);

	let Is_Registration = Base.starts_with("register")
		|| Base.starts_with("unregister")
		|| matches!(Base, "changeMany" | "clear" | "onDidChange");

	if Stock_Channels.contains(&Channel) && Is_Registration {
		return (
			"StockRenderer",
			String::from(
				"stock renderer owns this registration/change method on an audited stock channel",
			),
			"StockRendererChannelRule",
			true,
		);
	}

	if Base.starts_with("provide") || Base.starts_with("prepare") {
		return (
			"Mountain",
			String::from(
				"provider invocation method is Mountain-owned and never relays raw",
			),
			"ProviderInvocationRule",
			true,
		);
	}

	if Base.starts_with("emit") {
		return (
			"Split",
			String::from(
				"event wire stays transitional dual path until event ownership is migrated",
			),
			"EventWireSplitRule",
			true,
		);
	}

	if Split_Methods.contains(&Base) {
		return (
			"Split",
			String::from(
				"explicit transitional dual path: request/result or awaited registration",
			),
			"ExplicitSplitRule",
			true,
		);
	}

	(
		"Unclassified",
		String::from(
			"unclassified: no owner rule matched; preserve dual path and audit before classifying",
		),
		"UnclassifiedDefault",
		false,
	)
}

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

			Classified:true,
		});
	}

	Out
}

//! # DecisionPolicy::Policy: the non-inferable Land exceptions only
//!
//! ## Contract
//!
//! - `Operation_Classes`: the only authored decision family. The 23 timeout and
//!   retry rows are authored once in
//!   `Hosted::Backoff::Policy::Operation_Classes` (the single shared Rust const
//!   table that also backs `Hosted::Backoff::Policy::Class_Ceilings`) and
//!   re-exported here, so DecisionPolicy projects them as
//!   `OperationClass/<Class>` decisions without re-authoring any number.
//!   `Timeout_Milliseconds` is 0 when the class has no timeout and only a retry
//!   interval; `Retry_Milliseconds` is 0 when the class has no retry interval.
//! - RPC ownership, feature/capability/profile defaults and channel strings are
//!   NOT authored or projected here: they have generated owners
//!   (`MainThreadProtocol.ts`, the `Maintain.FeatureCore` projections and
//!   `channels.json`). Do not add a method list, channel list, feature table or
//!   ownership boolean to this file.
//!
//! ## Limits
//!
//! - Adding a row is a product-policy decision; extend the single table in
//!   `Hosted::Backoff::Policy` and read it through the generated lookup, never
//!   keep a local literal.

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

			Provenance:String::from("Hosted.Backoff.Policy#Operation_Classes"),
		});
	}

	Out
}

pub use Hosted::Backoff::Policy::{Operation_Class, Operation_Classes};

use super::Model::Decision;

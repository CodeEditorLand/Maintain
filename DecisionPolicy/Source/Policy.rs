//! # DecisionPolicy::Policy: the non-inferable Land exceptions only
//!
//! ## Contract
//!
//! - `Operation_Classes` plus the Common `IPC::Channel::Route`
//!   `Swallow`/`Tier`/`Alias` tables are the decision families projected here
//!   (ChannelRoute* kinds). The 23 timeout and retry rows are authored once in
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

/// Build the channel-route policy decisions from the single Common
/// `IPC::Channel::Route` tables: Swallow (channel, kind, owner), Tier
/// (prefix, capability) and Alias (channel, prefix). Keys are unique within
/// each kind; values carry the structured fields for typed renderers.
pub fn Channel_Route_Decisions() -> Vec<Decision> {

	let mut Out: Vec<Decision> = Vec::new();

	for (Channel, Kind, Owner) in Common::IPC::Channel::Route::Swallow {
		Out.push(Decision {
			Kind: String::from("ChannelRouteSwallow"),

			Key: format!("{Channel}|{Kind}|{Owner}"),

			Value: format!("Channel={Channel};Kind={Kind};Owner={Owner}"),

			Reason: String::from(
				"Channel route swallow policy row (renderer provider kind and owner)",
			),

			Provenance: String::from("Common.IPC.Channel.Route.Swallow"),
		});
	}

	for (Prefix, Capability) in Common::IPC::Channel::Route::Tier {
		Out.push(Decision {
			Kind:String::from("ChannelRouteTier"),

			Key:(*Prefix).to_string(),

			Value:format!("Capability={Capability}"),

			Reason:String::from("Channel route tier policy row (prefix governed by a FeatureCore capability)"),

			Provenance:String::from("Common.IPC.Channel.Route.Tier"),
		});
	}

	for (Channel, Prefix) in Common::IPC::Channel::Route::Alias {
		Out.push(Decision {
			Kind: String::from("ChannelRouteAlias"),

			Key: (*Channel).to_string(),

			Value: format!("Prefix={Prefix}"),

			Reason: String::from(
				"Channel route alias policy row (channel id to Mountain wire prefix)",
			),

			Provenance: String::from("Common.IPC.Channel.Route.Alias"),
		});
	}

	Out
}

/// Build the authored operation-class decision rows.
pub fn Operation_Class_Decisions() -> Vec<Decision> {

	let mut Out: Vec<Decision> = Vec::new();

	for Each in Operation_Classes {
		Out.push(Decision {
			Kind: String::from("OperationClass"),

			Key: Each.Class.to_string(),

			Value: format!(
				"TimeoutMs={};RetryMs={}",

				Each.Timeout_Milliseconds, Each.Retry_Milliseconds
			),

			Reason: Each.Reason.to_string(),

			Provenance: String::from("Hosted.Backoff.Policy#Operation_Classes"),
		});
	}

	Out
}

pub use Hosted::Backoff::Policy::{Operation_Class, Operation_Classes};

use super::Model::Decision;

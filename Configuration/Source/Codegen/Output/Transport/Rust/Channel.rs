//! # Codegen::Output::Transport::Rust::Channel: render one channel as a Rust struct literal line
//!
//! ## Contract
//!
//! - `Fn(Row:&Channel) -> String`: render one channel as a Rust struct literal
//!   line.

/// Render one channel as a Rust struct literal line.
pub fn Fn(Row:&Channel) -> String {
	let Proxy = match &Row.Proxy {
		Some(Value) => {
			format!(
				"Some(Common::Transport::Manifest::Entry::ProxyRef::New({}, \
				 {}))",
				super::Quote::Fn(&Value.ID),
				super::Quote::Fn(&Value.Interface)
			)
		},

		None => String::from("None"),
	};

	let Handler = match &Row.Handler {
		Some(Value) => {
			format!(
				"Some(Common::Transport::Manifest::Entry::HandlerRef::New({}, \
				 {}, {}))",
				super::Quote::Fn(&Value.Wire),
				super::Quote::Fn(&Value.Module),
				super::Quote::Fn(&Value.Function)
			)
		},

		None => String::from("None"),
	};

	format!(
		"\t\tCommon::Transport::Manifest::Entry::Channel {{ \
		 ID:Common::Transport::Manifest::Entry::ChannelId::New({}), \
		 Wire:Common::Transport::Manifest::Entry::Wire::{}, NumericId:{}, \
		 Kind:Common::Transport::Manifest::Entry::ChannelKind::{:?}, \
		 Methods:vec![{}], Events:vec![{}], Proxy:{Proxy}, Handler:{Handler}, \
		 Cancellation:Common::Transport::Manifest::Entry::Cancellation::None(), \
		 Backpressure:Common::Transport::Manifest::Entry::Backpressure::None(), \
		 Reconnect:Common::Transport::Manifest::Entry::Reconnect::None() }}",
		super::Quote::Fn(Row.ID.AsStr()),
		Row.Wire.AsStr(),
		Row.NumericId,
		Row.Kind,
		super::Names::Fn(&Row.Methods),
		super::Names::Fn(&Row.Events),
	)
}

use Common::Transport::Manifest::Entry::Channel;

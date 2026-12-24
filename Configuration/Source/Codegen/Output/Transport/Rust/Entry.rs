//! # Codegen::Output::Transport::Rust::Entry: render one entry as a Rust struct literal line
//!
//! ## Contract
//!
//! - `Fn(Row:&Entry) -> String`: render one entry as a Rust struct literal
//!   line.

use Common::Transport::Manifest::Entry::{Entry, PriorityName};

/// Render one entry as a Rust struct literal line.
pub fn Fn(Row:&Entry) -> String {
	let Shape = match Row.Shape.Source {
		Common::Transport::Manifest::Entry::ShapeSource::None => {
			String::from("Common::Transport::Manifest::Entry::ShapeRef::None()")
		},

		Source => {
			format!(
				"Common::Transport::Manifest::Entry::ShapeRef::New({}, {}, \
				 Common::Transport::Manifest::Entry::ShapeSource::{Source:?})",
				super::Quote::Fn(&Row.Shape.Name),
				super::Quote::Fn(&Row.Shape.SchemaId)
			)
		},
	};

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

	let Handler = format!(
		"Common::Transport::Manifest::Entry::HandlerRef::New({}, {}, {})",
		super::Quote::Fn(&Row.Handler.Wire),
		super::Quote::Fn(&Row.Handler.Module),
		super::Quote::Fn(&Row.Handler.Function)
	);

	let Effect = match &Row.EffectClaim {
		Some(Value) => {
			format!(
				"Some(Common::Transport::Manifest::Entry::EffectClaimRef::New({}, \
				 {}))",
				super::Quote::Fn(&Value.Domain),
				super::Quote::Fn(&Value.Method)
			)
		},

		None => String::from("None"),
	};

	let ChannelId = match &Row.ChannelId {
		Some(Value) => {
			format!(
				"Some(Common::Transport::Manifest::Entry::ChannelId::New({}))",
				super::Quote::Fn(Value.AsStr())
			)
		},

		None => String::from("None"),
	};

	format!(
		"\t\tCommon::Transport::Manifest::Entry::Entry {{ ID:String::from({}), \
		 Kind:Common::Transport::Manifest::Entry::Kind::{:?}, \
		 Direction:Common::Transport::Manifest::Entry::Direction::{:?}, \
		 Wire:Common::Transport::Manifest::Entry::Wire::{}, Shape:{Shape}, \
		 Proxy:{Proxy}, Handler:{Handler}, EffectClaim:{Effect}, \
		 ChannelId:{ChannelId}, \
		 Cancellation:Common::Transport::Manifest::Entry::Cancellation::None(), \
		 Priority:Common::IPC::Channel::Priority::Enum::{}, \
		 Owner:Common::Transport::Manifest::Entry::Plane::{}, \
		 Transports:{Transports} }}",
		super::Quote::Fn(&Row.ID),
		Row.Kind,
		Row.Direction,
		Row.Wire.AsStr(),
		PriorityName(&Row.Priority),
		Row.Owner.AsStr(),
		Transports = super::Wires::Fn(&Row.Transports)
	)
}

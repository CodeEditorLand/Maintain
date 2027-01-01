//! # DeriveSkyChannel::SkyChannel::Extract::Emit::Call::Notify: Whether one callee expression is `SendNotification::Fn` or `RelayToSky::Fn`.
//!
//! ## Contract
//!
//! - `Fn`: whether one callee expression is `SendNotification::Fn` or
//!   `RelayToSky::Fn`, whose second argument is the channel.
//!
//! ## Limits
//!
//! - One leaf of `DeriveSkyChannel::SkyChannel::Extract::Emit::Call`; the
//!   parent module owns the shared contract.

/// Whether one callee expression is `SendNotification::Fn` or
/// `RelayToSky::Fn`, whose second argument is the channel.
pub fn Fn(Callee: &syn::Expr) -> bool {
	let Path = match Callee {
		syn::Expr::Path(Value) => &Value.path,

		_ => return false,
	};

	Path.segments.iter().any(|Each| {
		let Segment = Each.ident.to_string();

		Segment == "SendNotification" || Segment == "RelayToSky"
	})
}

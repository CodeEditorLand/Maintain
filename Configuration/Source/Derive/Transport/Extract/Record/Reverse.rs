//! # Derive::Transport::Extract::Record::Reverse: One reverse route row.
//!
//! ## Contract
//!
//! - `Struct`: one reverse route row.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Transport::Extract::Record`; the parent module owns
//!   the shared contract.

/// One reverse route row.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Struct {

	/// The reverse route key.
	pub Key:String,

	/// `Notification` or `Request`.
	pub Kind:String,

	/// The ext-host proxy id.
	pub Shape:String,

	/// The ext-host method name.
	pub Proxy:String,

	/// The proxy family.
	pub Family:String,

	/// The handler id (`Reverse.ts#<Key>`).
	#[serde(rename = "HandlerId")]
	pub HandlerID:String,

	/// The sender or policy source.
	pub Source:String,
}

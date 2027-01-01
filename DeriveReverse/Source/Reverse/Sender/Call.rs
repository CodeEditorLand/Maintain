//! # DeriveReverse::Reverse::Sender::Call: One parsed Rust call: callee name, byte index and top-level arguments.
//!
//! ## Contract
//!
//! - `SenderCall`: one parsed Rust call: callee name, byte index and top-level
//!   arguments.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Sender`; the parent module owns the
//!   shared contract.

/// One parsed Rust call: callee name, byte index and top-level arguments.
#[derive(Clone)]
pub struct SenderCall {
	pub Name: String,

	pub Index: usize,

	pub Args: Vec<String>,
}

/// Validates one SenderCall row: Name is required.
pub fn Validate_SenderCall(Body: &SenderCall) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("DeriveReverseSenderCall: Name is required"));
	}

	Ok(())
}

// Canonical DeriveReverseSenderCall Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	SenderCallKind,
	"DeriveReverseSenderCall",
	SenderCall,
	Columns = ["Name", "Index", "Args"],
	Validate = Validate_SenderCall
);

/// Canonical Container row for one SenderCall.
pub type SenderCallContainer = Carrier::Row<SenderCallKind>;

impl SenderCall {
	/// Wraps this SenderCall row as one canonical Container row.
	pub fn As_Container(&self) -> SenderCallContainer {
		SenderCallContainer::From_Body(
			format!("DeriveReverseSenderCall:{}", self.Name),
			self.clone(),
		)
	}
}

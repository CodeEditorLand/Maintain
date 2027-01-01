//! # Runtime::Command::Output: the captured result of one command
//!
//! ## Contract
//!
//! - `CommandOutputRow`: the captured result of one finished command: `Code`,
//!   `Stdout` and `Stderr`; `Code` is the exit code or `-1` when the process
//!   was signalled.
//! - `MUST NOT` interpret a non-zero code as an error (mechanism: the type has
//!   no error variant and derives `Default`).
//! - `MUST NOT` hold the command line (mechanism: the type has only three
//!   fields).
//!
//! ## Limits
//!
//! - Does not distinguish a signalled process from exit code `-1`.
//! - Does not indicate truncation; callers capture the whole streams.
//! - Does not carry the program name or arguments.

/// The exit code and both streams of one finished command.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommandOutputRow {
	/// The process exit code, or `-1` when the process was signalled.
	pub Code: i32,

	/// Everything the program wrote to standard output.
	pub Stdout: String,

	/// Everything the program wrote to standard error.
	pub Stderr: String,
}

/// Validates one CommandOutputRow row: Stdout is required.
pub fn Validate_CommandOutputRow(
	Body: &CommandOutputRow,
) -> Result<(), String> {
	if Body.Stdout.trim().is_empty() {
		return Err(String::from(
			"RuntimeCommandOutputRow: Stdout is required",
		));
	}

	Ok(())
}

// Canonical RuntimeCommandOutputRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	CommandOutputRowKind,
	"RuntimeCommandOutputRow",
	CommandOutputRow,
	Columns = ["Code", "Stdout", "Stderr"],
	Validate = Validate_CommandOutputRow
);

/// Canonical Container row for one CommandOutputRow.
pub type CommandOutputRowContainer = Carrier::Row<CommandOutputRowKind>;

impl CommandOutputRow {
	/// Wraps this CommandOutputRow row as one canonical Container row.
	pub fn As_Container(&self) -> CommandOutputRowContainer {
		CommandOutputRowContainer::From_Body(
			format!("RuntimeCommandOutputRow:{}", self.Stdout),
			self.clone(),
		)
	}
}

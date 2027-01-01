//! # Serve::ParseArgument: read `--host` and `--port` from the host arguments
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Options`: reads `--host`/`-H` and `--port`/`-p` in the
//!   space-separated form and `--host=`/`--port=` in the inline form, and
//!   ignores every other word (the Rest server flags a package smoke passes:
//!   `--start-server`, `--without-connection-token`,
//!   `--accept-server-license-terms`, `--server-data-dir <dir>`).
//! - `Options::default()`: `Host = "127.0.0.1"`, `Port = 3000`.
//! - A port value is accepted only when it is an integer in `1..=65535`; an
//!   invalid port leaves the previous value and does not consume the next word.
//! - A `--host` value that starts with `-` or is missing leaves the previous
//!   value and does not consume the next word.
//!
//! ## Limits
//!
//! - Mirrors the former `Serve.mjs` parser; it does not validate that the host
//!   resolves or that the port is free (the listener owns both failures).

/// The host and port selected from the launcher arguments.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Options {

	pub Host: String,

	pub Port: u16,
}

impl Default for Options {

	fn default() -> Self {
		Self { Host: String::from("127.0.0.1"), Port: 3000 }
	}
}

/// Read `--host` and `--port` from the arguments, ignoring other flags.
pub fn Fn(Arguments: &[String]) -> Options {

	let mut Options = Options::default();

	let mut Index = 0;

	while Index < Arguments.len() {
		let Argument = Arguments[Index].as_str();

		if Argument == "--host" || Argument == "-H" {
			if let Some(Next) = Arguments.get(Index + 1) {
				if !Next.starts_with('-') {
					Options.Host = Next.clone();

					Index += 1;
				}
			}

			Index += 1;

			continue;
		}

		if Argument == "--port" || Argument == "-p" {
			if let Some(Next) =
				Arguments.get(Index + 1).and_then(|Each| Parse_Port(Each))

			{
				Options.Port = Next;

				Index += 1;
			}

			Index += 1;

			continue;
		}

		if let Some(Value) = Argument.strip_prefix("--host=") {
			Options.Host = Value.to_string();

			Index += 1;

			continue;
		}

		if let Some(Value) = Argument.strip_prefix("--port=") {
			if let Some(Port) = Parse_Port(Value) {
				Options.Port = Port;
			}

			Index += 1;

			continue;
		}

		Index += 1;
	}

	Options
}

fn Parse_Port(Text: &str) -> Option<u16> {

	let Text = Text.trim();

	if Text.is_empty() || !Text.bytes().all(|Each| Each.is_ascii_digit()) {
		return None;
	}

	let Port: u32 = Text.parse().ok()?;

	match Port > 0 && Port < 65_536 {
		true => Some(Port as u16),

		false => None,
	}
}

/// Validates one Options row: Host is required.
pub fn Validate_Options(Body: &Options) -> Result<(), String> {

	if Body.Host.trim().is_empty() {
		return Err(String::from("ServeOptions: Host is required"));
	}

	Ok(())
}

// Canonical ServeOptions Container kind (`Body = Options`).
Carrier::Define_Container_Kind!(
	OptionsKind,

	"ServeOptions",

	Options,

	Columns = ["Host", "Port"],

	Validate = Validate_Options
);

/// Canonical Container row for one Options.
pub type OptionsContainer = Carrier::Row<OptionsKind>;

impl Options {

	/// Wraps this Options row as one canonical Container row.
	pub fn As_Container(&self) -> OptionsContainer {
		OptionsContainer::From_Body(
			format!("ServeOptions:{}", self.Host),

			self.clone(),
		)
	}
}

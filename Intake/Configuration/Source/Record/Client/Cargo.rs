//! # Intake::Record::Client::Cargo: read the exchange configuration
//!
//! ## Contract
//!
//! - `Struct::Cargo() -> Result<Option<Struct>>`: read the construction
//!   configuration from the environment; `Ok(None)` means `Frozen`.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Record::Client`; the parent module owns the shared
//!   contract.

impl RecordClient {

	/// Read the construction configuration from the environment.
	///
	/// `Ok(None)` means the caller explicitly chose `Frozen`: no exchange runs
	/// and the Element uses its checked-in Plan. A missing configuration in
	/// `Development` mode is a refusal, never a fallback.
	///
	/// # Errors
	///
	/// Returns `Err` when a tracked variable cannot be watched, when
	/// `LAND_QUERY_MODE` is not `Development` or `Frozen`, when a required
	/// variable is missing or relative, when `LAND_MAINTAIN` is not a file or
	/// `LAND_EDITOR` is not a directory, or when `LAND_EDITOR_PIN` is not a
	/// 40-character commit ID.
	pub fn Cargo() -> Result<Option<Self>> {
		for Key in crate::Contract::Tracked::Const {
			Compositional::Build::Build::BuildBuild::Emit_Watch_Env(Key)?;
		}

		match Hosted::Environment::Read::String("LAND_QUERY_MODE").as_deref() {
			Some("Frozen") => {
				return Ok(None);
			},

			Some("Development") => {},

			None => {},

			_ => {
				return Err(
					"LAND_QUERY_MODE must be Development or Frozen".into()
				);
			},
		}

		let Tool = crate::File::Absolute::Fn("LAND_MAINTAIN")?;

		let Editor = crate::File::Absolute::Fn("LAND_EDITOR")?;

		let Store = crate::File::Absolute::Fn("LAND_KNOWLEDGE")?;

		let Pin = crate::File::Read::Fn("LAND_EDITOR_PIN")?;

		match Tool.is_file() && Editor.is_dir() {
			true => {},

			false => {
				return Err(format!(
					"LAND_MAINTAIN must name a file and LAND_EDITOR a \
					 directory: {} / {}",
					Tool.display(),

					Editor.display()
				));
			},
		}

		match Pin.len() == 40
			&& Pin.bytes().all(|Byte| Byte.is_ascii_hexdigit())

		{
			true => {},

			false => {
				return Err("LAND_EDITOR_PIN must be a full 40-character \
				            commit ID"
					.into());
			},
		}

		Compositional::Build::Build::BuildBuild::Emit_Watch(
			&Tool.display().to_string(),
		)?;

		Ok(Some(Self {
			Context:crate::Record::Context::RecordContextRow::Cargo()?,

			Editor,

			Pin:Pin.to_ascii_lowercase(),

			Store,

			Tool,
		}))
	}
}

use crate::Contract::Result::ContractResultType as Result;

use super::RecordClient;

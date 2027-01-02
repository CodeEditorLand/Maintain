//! # Intake::Record::Client::Call: send one request to the host tool
//!
//! ## Contract
//!
//! - `Struct::Call(&self, Request:&Request) -> Result<Reply>`: spawn the host
//!   tool's `Exchange` subcommand, send one JSON request on stdin and parse one
//!   JSON reply.
//! - Delegates spawn, `Stdin::Bytes(Bytes)` writing, inherited stderr,
//!   whole-stdout capture and reap to `Hosted::Process::Run::Block` with the
//!   tool path, verbatim `Exchange --Editor --Revision --Store` arguments and
//!   `OutputLimit: usize::MAX`.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Record::Client`; the parent module owns the shared
//!   contract.
//! - A non-zero exit is reported as its exit code (`-1` when the child died by
//!   signal) instead of the platform `ExitStatus` display text.

impl RecordClient {
	/// Send one request to the host tool and return its reply.
	///
	/// # Errors
	///
	/// Returns `Err` when the request cannot be serialized or exceeds `Limit`,
	/// when the tool cannot be spawned or written to, when it exits non-zero,
	/// when the reply exceeds `Limit`, or when the reply is not valid JSON.
	pub fn Call(&self, Request: &Request) -> Result<Reply> {
		let Bytes = match serde_json::to_vec(Request) {
			Ok(It) => It,

			Err(Cause) => {
				return Err(Cause.to_string());
			},
		};

		match Bytes.len() <= Limit {
			true => {},

			false => {
				return Err(format!(
					"exchange request is {} bytes",
					Bytes.len()
				));
			},
		}

		let mut Specification = Hosted::Process::Specification::Specification::New(&self.Tool)
			.With_Arguments([
				String::from("Exchange"),
				String::from("--Editor"),
				self.Editor.to_string_lossy().into_owned(),
				String::from("--Revision"),
				self.Pin.clone(),
				String::from("--Store"),
				self.Store.to_string_lossy().into_owned(),
			])
			.With_OutputLimit(usize::MAX)
			.With_Stderr(Hosted::Process::Output::Output::Inherit);

		// The child reads to EOF before answering. No shell, no nested Cargo
		// and no arbitrary command ever reaches the host.
		Specification.Stdin = Hosted::Process::Stdin::Stdin::Bytes(Bytes);

		let Outcome = Hosted::Process::Run::Block(
			&Specification,
			&Hosted::Process::Cancellation::New(),
		)
		.map_err(|Why| {
			match Why {
				Hosted::Process::Error::Error::Spawn { Message, .. } => {
					format!("cannot start {}: {}", self.Tool.display(), Message)
				},

				Hosted::Process::Error::Error::Wait { Message }
				| Hosted::Process::Error::Error::Runtime { Message } => Message,
			}
		})?;

		if let Some(Message) = Outcome.InputError {
			return Err(Message);
		}

		if !Outcome.Success {
			return Err(format!(
				"Maintain refused the exchange: exit code {}",
				Outcome.ExitCode.unwrap_or(-1)
			));
		}

		let Stdout = &Outcome.Stdout.Bytes;

		if Stdout.len() > Limit {
			return Err(format!("exchange reply is {} bytes", Stdout.len()));
		}

		match serde_json::from_slice(Stdout) {
			Ok(It) => Ok(It),

			Err(Cause) => Err(format!("malformed exchange reply: {}", Cause)),
		}
	}
}

use crate::{
	Contract::{Limit::Const as Limit, Result::ContractResultType as Result},
	Record::{
		Reply::RecordReply as Reply,
		Request::RecordRequestEnum as Request,
	},
};
use super::RecordClient;

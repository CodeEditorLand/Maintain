//! # Intake::Record::Client::Call: send one request to the host tool
//!
//! ## Contract
//!
//! - `Struct::Call(&self, Request:&Request) -> Result<Reply>`: spawn the host
//!   tool's `Exchange` subcommand, send one JSON request on stdin and parse one
//!   JSON reply.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Record::Client`; the parent module owns the shared
//!   contract.

use std::io::Write;
use std::process::{Command, Stdio};

use crate::Contract::Limit::Const as Limit;
use crate::Contract::Result::Type as Result;
use crate::Record::Reply::Enum as Reply;
use crate::Record::Request::Enum as Request;

use super::Struct;

impl Struct {
	/// Send one request to the host tool and return its reply.
	///
	/// # Errors
	///
	/// Returns `Err` when the request cannot be serialized or exceeds `Limit`,
	/// when the tool cannot be spawned or written to, when it exits non-zero,
	/// when the reply exceeds `Limit`, or when the reply is not valid JSON.
	pub fn Call(&self, Request:&Request) -> Result<Reply> {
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

		let mut Child = match Command::new(&self.Tool)
			.arg("Exchange")
			.arg("--Editor")
			.arg(&self.Editor)
			.arg("--Revision")
			.arg(&self.Pin)
			.arg("--Store")
			.arg(&self.Store)
			.stdin(Stdio::piped())
			.stdout(Stdio::piped())
			.stderr(Stdio::inherit())
			.spawn()
		{
			Ok(It) => It,

			Err(Cause) => {
				return Err(format!(
					"cannot start {}: {}",
					self.Tool.display(),
					Cause
				));
			},
		};

		// The child reads to EOF before answering. No shell, no nested Cargo
		// and no arbitrary command ever reaches the host.
		let Sent = match Child.stdin.take() {
			Some(mut In) => {
				In.write_all(&Bytes).map_err(|Cause| Cause.to_string())
			},

			None => Err("missing child stdin".to_string()),
		};

		match Sent {
			Ok(_) => {},

			Err(Cause) => {
				let _ = Child.kill();

				let _ = Child.wait();

				return Err(Cause);
			},
		}

		let Output = match Child.wait_with_output() {
			Ok(It) => It,

			Err(Cause) => {
				return Err(Cause.to_string());
			},
		};

		match Output.status.success() {
			true => {},

			false => {
				return Err(format!(
					"Maintain refused the exchange: {}",
					Output.status
				));
			},
		}

		match Output.stdout.len() <= Limit {
			true => {},

			false => {
				return Err(format!(
					"exchange reply is {} bytes",
					Output.stdout.len()
				));
			},
		}

		match serde_json::from_slice(&Output.stdout) {
			Ok(It) => Ok(It),

			Err(Cause) => Err(format!("malformed exchange reply: {}", Cause)),
		}
	}
}

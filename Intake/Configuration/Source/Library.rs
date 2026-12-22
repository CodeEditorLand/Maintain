//! # Intake: the typed exchange between an Element build and Maintain
//!
//! ## Contract
//!
//! - `Hash(Bytes:&[u8]) -> String`: lowercase hex SHA-256 of `Bytes`.
//! - `Seal<T:Serialize>(Record:&T) -> Result<String>`: SHA-256 of the record's
//!   JSON bytes; refuses a serialization failure.
//! - `Context::Cargo() -> Result<Self>`: the build context from Cargo
//!   environment variables.
//! - `Client::Cargo() -> Result<Option<Self>>`: read the exchange
//!   configuration; `Ok(None)` when `LAND_QUERY_MODE=Frozen`.
//! - `Client::Call(&self, Request:&Request) -> Result<Reply>`: spawn the
//!   Maintain tool's `Exchange` subcommand, send one JSON request on stdin and
//!   parse one JSON reply.
//! - `Client::ReadRequire(Path:&Path) -> Result<String>`: read and watch a
//!   `Require` document.
//! - `Client::RecordPath(&self, Scope:&str, Identity:&str) -> Result<PathBuf>`:
//!   the path of one content-addressed record.
//! - `WriteIfChanged(Path:&Path, Bytes:&[u8]) -> Result<()>`: atomically write
//!   bytes unless the file already holds them.
//! - `GeneratorSource(Root:&Path) -> Result<String>`: digest of every file
//!   under `Cargo.toml` and `Configuration/Source/`.
//! - `MUST` refuse a missing configuration variable in `Development` mode, a
//!   relative path for the tool, Editor root or knowledge store, a revision
//!   that is not a full 40-character commit ID, a request or reply above
//!   `Limit`, a `Require` above `RequireLimit`, a generator source symlink or
//!   non-UTF-8 path, and a record scope outside `Map`/`Plan`/`Export` or an
//!   identity not 64 lowercase hex characters (mechanism: `Result` `Err` checks
//!   in `Client::Cargo`, `Call`, `ReadRequire`, `RecordPath` and
//!   `GeneratorSource`).
//! - `MUST` emit `cargo:rerun-if-changed` for every tracked environment
//!   variable, watched file and directory it reads (mechanism:
//!   `Compositional::Build::Build::Emit_Watch_Env` and `Emit_Watch`).
//!
//! ## Limits
//!
//! - Does not set a subprocess timeout; a hung host blocks the build.
//! - The protocol is one-shot JSON over stdin/stdout, with no streaming and no
//!   length prefix; this client enforces `Limit` on request and reply.
//! - Does not verify a reply's identity against the bytes it names; callers
//!   check that.
//! - `ArtifactLimit` is declared here but not enforced by this client.
//!
//! Crate root: `Library.rs` declares `Feature` and owns the exchange wire
//! types, `Client` and its helpers.
//!
//! Implementation detail: `Read` is used by `Context::Cargo`; `Absolute` is
//! used by `Client::Cargo`; `Walk` is used by `GeneratorSource`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

pub mod Feature;

/// The parser tree and the dispatch.
pub mod CLI;

use std::{
	env,
	fs,
	io::Write,
	path::{Path, PathBuf},
	process::{Command, Stdio},
};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

/// The protocol identity every record carries.
pub const Schema:&str = "Land.Construction.Exchange/1";

/// The largest request or reply this client will send or accept.
pub const Limit:usize = 16 * 1024 * 1024;

/// The largest generated artifact a caller may export.
pub const ArtifactLimit:usize = 4 * 1024 * 1024;

/// The largest `Require` document a caller may send.
pub const RequireLimit:usize = 64 * 1024;

/// The environment variables whose change must re-run the build script.
pub const Tracked:&[&str] = &[
	"LAND_QUERY_MODE",
	"LAND_MAINTAIN",
	"LAND_EDITOR",
	"LAND_EDITOR_PIN",
	"LAND_KNOWLEDGE",
	"LAND_MOUNTAIN_RECEIPT",
];

/// A result whose failure is a refusal reason, not an error chain.
pub type Result<T> = std::result::Result<T, String>;

/// The lowercase hex SHA-256 of these bytes.
pub fn Hash(Bytes:&[u8]) -> String {

	let mut Hasher = Sha256::new();

	Hasher.update(Bytes);

	hex::encode(Hasher.finalize())
}

/// The content address of a record: the SHA-256 of its own JSON.
///
/// # Errors
///
/// Returns `Err` when `Record` cannot be serialized to JSON.
pub fn Seal<T:Serialize>(Record:&T) -> Result<String> {

	match serde_json::to_vec(Record) {
		Ok(It) => Ok(Hash(&It)),

		Err(Cause) => Err(Cause.to_string()),
	}
}

/// The build identity a record is scoped to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Context {

	/// The Element package name.
	pub Element:String,

	/// The host triple the build runs on.
	pub Host:String,

	/// The target triple the build produces for.
	pub Target:String,

	/// The Cargo profile (`debug` or `release`).
	pub Profile:String,

	/// Enabled Cargo features, sorted, so the identity is order-independent.
	pub Features:Vec<String>,
}

impl Context {

	/// The context Cargo is currently building in.
	///
	/// # Errors
	///
	/// Returns `Err` when a required Cargo environment variable is absent.
	pub fn Cargo() -> Result<Self> {
		let mut Features:Vec<String> = env::vars()
			.map(|(Key, _)| Key)
			.filter(|Key| Key.starts_with("CARGO_FEATURE_"))
			.collect();

		Features.sort();

		Ok(Self {
			Element:Read("CARGO_PKG_NAME")?,

			Features,

			Host:Read("HOST")?,

			Profile:Read("PROFILE")?,

			Target:Read("TARGET")?,
		})
	}
}

/// One construction request.
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "Kind", deny_unknown_fields)]
pub enum Request {

	/// Ask Maintain for a construction declared in a `Require` document.
	Query {
		/// The build identity the request is scoped to.
		Context:Context,

		/// The `Require` document text.
		Require:String,

		/// The demand name inside the requirement.
		Demand:String,
	},

	/// Return the bytes an Element actually generated.
	Export {
		/// The build identity the request is scoped to.
		Context:Context,

		/// The offer the Element realizes.
		Offer:String,

		/// The generator source identity.
		GeneratorSource:String,

		/// The generated artifact bytes.
		Artifact:String,
	},

	/// Ask for a realization selected for a downstream consumer.
	Consume {
		/// The build identity the request is scoped to.
		Context:Context,

		/// The `Require` document text.
		Require:String,

		/// The receipt of the producer.
		Receipt:String,
	},
}

/// What Maintain derived for a demand. Immutable once published.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Offer {

	/// The protocol schema identity.
	pub Schema:String,

	/// The build identity the offer is scoped to.
	pub Context:Context,

	/// The hash of the `Require` document that produced it.
	pub RequireHash:String,

	/// The demand name.
	pub Demand:String,

	/// The pinned upstream revision.
	pub Revision:String,

	/// The derived projection as JSON.
	pub Projection:Value,
}

/// What an Element actually emitted, as observed by an independent parser.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {

	/// The protocol schema identity.
	pub Schema:String,

	/// `Materialized` is the only stage a build script can establish.
	pub Stage:String,

	/// The build identity the observation is scoped to.
	pub Context:Context,

	/// The offer that was realized.
	pub Offer:String,

	/// The generator source identity.
	pub GeneratorSource:String,

	/// The digest of the artifact bytes.
	pub ArtifactHash:String,

	/// The generated artifact bytes.
	pub Artifact:String,

	/// The public surface, sorted. Syntactic only: never a qualification.
	pub Surface:Vec<String>,
}

/// A realization selected for one downstream consumer.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConsumerProjection {

	/// The protocol schema identity.
	pub Schema:String,

	/// The downstream consumer's build identity.
	pub Consumer:Context,

	/// The hash of the consumer's `Require` document.
	pub RequireHash:String,

	/// The producer receipt.
	pub Receipt:String,

	/// The map identity.
	pub Map:String,

	/// The producer's build identity.
	pub Producer:Context,

	/// The pinned upstream revision.
	pub Revision:String,

	/// The demand name.
	pub Demand:String,

	/// The digest of the artifact bytes.
	pub ArtifactHash:String,

	/// The public surface, sorted.
	pub Surface:Vec<String>,

	/// The realization stage.
	pub Stage:String,
}

/// One answer to one request.
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "Kind", deny_unknown_fields)]
pub enum Reply {

	/// The offer derived for a query.
	Offered {
		/// The content address of the reply record.
		Identity:String,

		/// The derived offer.
		Offer:Offer,
	},

	/// The observation of an export.
	Observed {
		/// The content address of the reply record.
		Identity:String,

		/// The map identity.
		Map:String,

		/// The observed artifact.
		Observation:Observation,
	},

	/// The projection selected for a consume request.
	Projected {
		/// The content address of the reply record.
		Identity:String,

		/// The consumer projection.
		Projection:ConsumerProjection,
	},
}

/// A configured development-mode exchange client.
pub struct Client {

	/// The Maintain executable to spawn.
	Tool:PathBuf,

	/// The Editor root directory.
	Editor:PathBuf,

	/// The pinned upstream revision, lowercased.
	Pin:String,

	/// The knowledge store root records publish into.
	Store:PathBuf,

	/// The build identity the client is scoped to.
	pub Context:Context,
}

impl Client {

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
		for Key in Tracked {
			Compositional::Build::Build::Emit_Watch_Env(Key)?;
		}

		match env::var("LAND_QUERY_MODE").as_deref() {
			Ok("Frozen") => {
				return Ok(None);
			},

			Ok("Development") => {},

			Err(env::VarError::NotPresent) => {},

			_ => {
				return Err(
					"LAND_QUERY_MODE must be Development or Frozen".into()
				);
			},
		}

		let Tool = Absolute("LAND_MAINTAIN")?;

		let Editor = Absolute("LAND_EDITOR")?;

		let Store = Absolute("LAND_KNOWLEDGE")?;

		let Pin = Read("LAND_EDITOR_PIN")?;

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

		Compositional::Build::Build::Emit_Watch(&Tool.display().to_string())?;

		Ok(Some(Self {
			Context:Context::Cargo()?,

			Editor,

			Pin:Pin.to_ascii_lowercase(),

			Store,

			Tool,
		}))
	}

	/// The pinned upstream revision.
	pub fn Pin(&self) -> &str { &self.Pin }

	/// The knowledge root the exchange publishes into.
	pub fn Store(&self) -> &Path { &self.Store }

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

	/// Read a `Require` document and declare it as a build input.
	///
	/// # Errors
	///
	/// Returns `Err` when the watch cannot be emitted, the file cannot be
	/// read, or its length exceeds `RequireLimit`.
	pub fn ReadRequire(Path:&Path) -> Result<String> {
		Compositional::Build::Build::Emit_Watch(&Path.display().to_string())?;

		let Text = match fs::read_to_string(Path) {
			Ok(It) => It,

			Err(Cause) => {
				return Err(format!(
					"cannot read {}: {}",

					Path.display(),

					Cause
				));
			},
		};

		match Text.len() <= RequireLimit {
			true => Ok(Text),

			false => {
				Err(format!(
					"{} is {} bytes, above the {} byte budget",

					Path.display(),

					Text.len(),

					RequireLimit
				))
			},
		}
	}

	/// The path a content-addressed record lives at.
	///
	/// # Errors
	///
	/// Returns `Err` when `Scope` is not `Map`, `Plan` or `Export`, or when
	/// `Identity` is not 64 lowercase hex characters.
	pub fn RecordPath(&self, Scope:&str, Identity:&str) -> Result<PathBuf> {
		match matches!(Scope, "Map" | "Plan" | "Export") {
			true => {},

			false => {
				return Err(format!("unknown knowledge scope: {}", Scope));
			},
		}

		match Identity.len() == 64
			&& Identity
				.bytes()
				.all(|Byte| matches!(Byte, b'0'..=b'9' | b'a'..=b'f'))

		{
			true => {},

			false => {
				return Err(
					"a record identity is 64 lowercase hex characters".into()
				);
			},
		}

		Ok(self
			.Store
			.join(Scope)
			.join("Construction")
			.join(format!("{}.redb", Identity)))
	}
}

/// Write these bytes to `Path`, unless it already holds them.
///
/// The write is staged beside the destination and renamed into place, so a
/// reader never observes a partial file. Only `OUT_DIR` is written here.
///
/// # Errors
///
/// Returns `Err` when the existing file cannot be read, the staged file
/// cannot be created or written, or the rename fails.
pub fn WriteIfChanged(Path:&Path, Bytes:&[u8]) -> Result<()> {

	match fs::read(Path) {
		Ok(Old) => {
			match Old == Bytes {
				true => {
					return Ok(());
				},

				false => {},
			}
		},

		Err(Cause) => {
			match Cause.kind() {
				std::io::ErrorKind::NotFound => {},

				_ => {
					return Err(Cause.to_string());
				},
			}
		},
	}

	static Serial:std::sync::atomic::AtomicU64 =
		std::sync::atomic::AtomicU64::new(0);

	let (Stage, mut File) = loop {
		let Candidate = Path.with_extension(format!(
			"stage-{}-{}",

			std::process::id(),

			Serial.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
		));

		match fs::OpenOptions::new()
			.write(true)
			.create_new(true)
			.open(&Candidate)

		{
			Ok(It) => {
				break (Candidate, It);
			},

			Err(Cause) => {
				match Cause.kind() {
					std::io::ErrorKind::AlreadyExists => {
						continue;
					},

					_ => {
						return Err(Cause.to_string());
					},
				}
			},
		}
	};

	let Written = File.write_all(Bytes);

	drop(File);

	let Result = Written.and_then(|_| fs::rename(&Stage, Path));

	match Result.is_err() {
		true => {
			let _ = fs::remove_file(&Stage);
		},

		false => {},
	}

	Result.map_err(|Cause| Cause.to_string())
}

/// The identity of the code that generated an artifact.
///
/// This is the generator's *source* identity: the digest of every file under
/// `Cargo.toml` and `Configuration/Source/`. It is not proof of the compiled
/// macro binary or of the toolchain that built it.
///
/// # Errors
///
/// Returns `Err` when a watch cannot be emitted, a path is a symlink, a path
/// is not UTF-8, or a file or directory cannot be read.
pub fn GeneratorSource(Root:&Path) -> Result<String> {

	let mut Parts:Vec<(String, String)> = Vec::new();

	for Each in ["Cargo.toml", "Configuration/Source"] {
		let Path = Root.join(Each);

		Compositional::Build::Build::Emit_Watch(&Path.display().to_string())?;

		Walk(Root, &Path, &mut Parts)?;
	}

	Parts.sort();

	Seal(&Parts)
}

/// Collect every regular file under `Path` as (relative name, digest).
fn Walk(Root:&Path, Path:&Path, Into:&mut Vec<(String, String)>) -> Result<()> {

	let Metadata = match fs::symlink_metadata(Path) {
		Ok(It) => It,

		Err(Cause) => {
			return Err(format!("{}: {}", Path.display(), Cause));
		},
	};

	match Metadata.file_type().is_symlink() {
		true => {
			return Err(format!(
				"{}: a generator source may not be a symlink",

				Path.display()
			));
		},

		false => {},
	}

	match Metadata.is_dir() {
		true => {
			let Entries = match fs::read_dir(Path) {
				Ok(It) => It,

				Err(Cause) => {
					return Err(format!("{}: {}", Path.display(), Cause));
				},
			};

			for Each in Entries {
				Walk(
					Root,

					&(match Each {
						Ok(It) => It,

						Err(Cause) => {
							return Err(Cause.to_string());
						},
					})
					.path(),

					Into,
				)?;
			}

			Ok(())
		},

		false => {
			let Name = match Path.strip_prefix(Root) {
				Ok(It) => It,

				Err(_) => Path,
			};

			let Name = match Name.to_str() {
				Some(It) => It.replace('\\', "/"),

				None => {
					return Err(format!(
						"{}: a generator path is not UTF-8",

						Path.display()
					));
				},
			};

			Into.push((
				Name,

				Hash(
					&(match fs::read(Path) {
						Ok(It) => It,

						Err(Cause) => {
							return Err(format!(
								"{}: {}",

								Path.display(),

								Cause
							));
						},
					}),
				),
			));

			Ok(())
		},
	}
}

/// An environment variable, refused when absent.
fn Read(Key:&str) -> Result<String> {

	match env::var(Key) {
		Ok(It) => Ok(It),

		Err(_) => Err(format!("{} is not set", Key)),
	}
}

/// An environment variable that must name an absolute path.
fn Absolute(Key:&str) -> Result<PathBuf> {

	let Path = PathBuf::from(match env::var(Key) {
		Ok(It) => It,

		Err(_) => {
			return Err(format!(
				"{} is required; configure development or choose Frozen \
				 explicitly",
				Key
			));
		},
	});

	match Path.is_absolute() {
		true => Ok(Path),

		false => Err(format!("{} must be an absolute path", Key)),
	}
}

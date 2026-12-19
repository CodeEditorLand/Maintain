//! # Intake: the typed exchange between an Element build and Maintain
//!
//! ## What this is
//!
//! The wire types and the host-side client for one construction exchange. An
//! Element's `build.rs` sends one `Request` to the Maintain executable and
//! receives one `Reply`; every record carries its own SHA-256 identity, so a
//! reply can be verified against the bytes it names.
//!
//! Three requests, one per direction of the exchange:
//!
//! - `Query` - the Element asks for a construction it declared in `Require/`.
//! - `Export` - the Element returns the bytes it actually generated.
//! - `Consume` - a downstream Element asks for a selected realization.
//!
//! ## Why it exists
//!
//! Mountain and Rest must reach Maintain without inheriting its dependency
//! closure. This crate depends on serde, serde_json, sha2 and hex - nothing
//! else - so a build script can call Maintain without pulling OXC, Salsa, Git
//! or redb into an Element's graph. The protocol is the seam: Maintain's
//! internals may change freely on one side of it, and the Elements on the
//! other.
//!
//! A build script is the caller, so this is a build-time client and not a
//! runtime one. It prints `cargo:rerun-if-changed` for every input it reads,
//! which is what makes Cargo skip the exchange when nothing relevant changed.
//!
//! ## What it refuses
//!
//! - A missing configuration variable in `Development` mode: refused, never a
//!   silent fallback to a stale checked-in Plan.
//! - A relative path for the tool, the Editor root or the knowledge store:
//!   refused, because a build directory moves and the record root must not.
//! - A revision that is not a full 40-character commit ID: refused, because a
//!   branch or a short SHA would make the observation depend on mutable state.
//! - A request or reply above its budget: refused, so a malformed exchange
//!   cannot exhaust the build.
//! - A generator source containing a symlink or a non-regular file: refused,
//!   because the fingerprint would then describe something other than the bytes
//!   that were compiled.
//! - A record path with a scope outside `Plan`/`Export`/`Map` or an identifier
//!   that is not 64 lowercase hex characters: refused.
//!
//! Implementation detail: the child reads its request to EOF before answering,
//! so there is no streaming protocol and no length prefix. The 16 MB ceiling is
//! enforced on both sides. There is no subprocess timeout here; a hung host
//! blocks the build, which is the honest failure for a trusted local tool and a
//! gap for an untrusted one.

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
	pub Element:String,

	pub Host:String,

	pub Target:String,

	pub Profile:String,

	/// Enabled Cargo features, sorted, so the identity is order-independent.
	pub Features:Vec<String>,
}

impl Context {
	/// The context Cargo is currently building in.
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
	Query {
		Context:Context,

		Require:String,

		Demand:String,
	},

	Export {
		Context:Context,

		Offer:String,

		GeneratorSource:String,

		Artifact:String,
	},

	Consume {
		Context:Context,

		Require:String,

		Receipt:String,
	},
}

/// What Maintain derived for a demand. Immutable once published.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Offer {
	pub Schema:String,

	pub Context:Context,

	pub RequireHash:String,

	pub Demand:String,

	pub Revision:String,

	pub Projection:Value,
}

/// What an Element actually emitted, as observed by an independent parser.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
	pub Schema:String,

	/// `Materialized` is the only stage a build script can establish.
	pub Stage:String,

	pub Context:Context,

	pub Offer:String,

	pub GeneratorSource:String,

	pub ArtifactHash:String,

	pub Artifact:String,

	/// The public surface, sorted. Syntactic only: never a qualification.
	pub Surface:Vec<String>,
}

/// A realization selected for one downstream consumer.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConsumerProjection {
	pub Schema:String,

	pub Consumer:Context,

	pub RequireHash:String,

	pub Receipt:String,

	pub Map:String,

	pub Producer:Context,

	pub Revision:String,

	pub Demand:String,

	pub ArtifactHash:String,

	pub Surface:Vec<String>,

	pub Stage:String,
}

/// One answer to one request.
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "Kind", deny_unknown_fields)]
pub enum Reply {
	Offered { Identity:String, Offer:Offer },

	Observed { Identity:String, Map:String, Observation:Observation },

	Projected { Identity:String, Projection:ConsumerProjection },
}

/// A configured development-mode exchange client.
pub struct Client {
	Tool:PathBuf,

	Editor:PathBuf,

	Pin:String,

	Store:PathBuf,

	pub Context:Context,
}

impl Client {
	/// Read the construction configuration from the environment.
	///
	/// `Ok(None)` means the caller explicitly chose `Frozen`: no exchange runs
	/// and the Element uses its checked-in Plan. A missing configuration in
	/// `Development` mode is a refusal, never a fallback.
	pub fn Cargo() -> Result<Option<Self>> {
		for Key in Tracked {
			Connective::Build::Build::Emit_Watch_Env(Key)?;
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

		Connective::Build::Build::Emit_Watch(&Tool.display().to_string())?;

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
	pub fn ReadRequire(Path:&Path) -> Result<String> {
		Connective::Build::Build::Emit_Watch(&Path.display().to_string())?;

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
/// `Cargo.toml` and `Source/`. It is not proof of the compiled macro binary or
/// of the toolchain that built it.
pub fn GeneratorSource(Root:&Path) -> Result<String> {
	let mut Parts:Vec<(String, String)> = Vec::new();

	for Each in ["Cargo.toml", "Configuration/Source"] {
		let Path = Root.join(Each);

		Connective::Build::Build::Emit_Watch(&Path.display().to_string())?;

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
				let Entry = match Each {
					Ok(It) => It,

					Err(Cause) => {
						return Err(Cause.to_string());
					},
				};

				Walk(Root, &Entry.path(), Into)?;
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

			let Bytes = match fs::read(Path) {
				Ok(It) => It,

				Err(Cause) => {
					return Err(format!("{}: {}", Path.display(), Cause));
				},
			};

			Into.push((Name, Hash(&Bytes)));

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
	let Text = match env::var(Key) {
		Ok(It) => It,

		Err(_) => {
			return Err(format!(
				"{} is required; configure development or choose Frozen \
				 explicitly",
				Key
			));
		},
	};

	let Path = PathBuf::from(Text);

	match Path.is_absolute() {
		true => Ok(Path),

		false => Err(format!("{} must be an absolute path", Key)),
	}
}

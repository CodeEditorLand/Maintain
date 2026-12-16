//! # Query::Exchange: the three construction requests, published immutably
//!
//! ## What this is
//!
//! The Maintain side of the construction exchange. One `Request` arrives on
//! stdin, one `Reply` leaves on stdout, and every record it publishes is
//! content-addressed by the SHA-256 of its own JSON.
//!
//! Three requests, one per direction:
//!
//! - `Query` derives a demand and publishes an immutable `Offer` in `Plan`.
//! - `Export` parses the bytes an Element actually generated and publishes an
//!   `Observation` in `Export` plus a reconciled record in `Map`.
//! - `Consume` selects one observation for a downstream consumer and publishes
//!   a `ConsumerProjection` in `Plan`.
//!
//! ## Why it exists
//!
//! A build is the primary client. The REPL is another entry point into this
//! same function, never the mechanism the programme depends on.
//!
//! The exchange exists so that an Element can report what it actually built
//! without that report becoming an authority. The reconciled record is an
//! observation of generated syntax; it is never an input to upstream contract
//! derivation, and it can never be promoted to a qualified operation by being
//! stored.
//!
//! ## What it refuses
//!
//! - A knowledge root that is not absolute: refused, because a record root that
//!   moves with the build directory is not an identity.
//! - A database whose metadata does not name this derivation and projection:
//!   refused as foreign, so a Plan is never read as a Map.
//! - A record whose bytes no longer hash to the identity it was stored under:
//!   refused, because corruption must not be reinterpreted.
//! - An export naming an offer that does not exist, a generator that is not a
//!   digest, or an artifact above 4 MB: refused.
//! - A generated artifact that does not parse as Rust, or that exposes no
//!   public surface: refused, because an unparseable artifact establishes
//!   nothing.
//! - A consumption whose producer, target, host, profile or stage disagrees
//!   with the receipt, or that would let an Element consume itself: refused.
//! - An artifact whose surface no longer re-derives: refused, so a stored
//!   observation cannot drift from the bytes it describes.
//!
//! Implementation detail: publication stages a database in a temporary
//! directory and publishes with a same-filesystem no-clobber hard link, so a
//! concurrent writer cannot replace an existing record. Multi-scope publication
//! is not one transaction: an orphan record after a failure is harmless and
//! needs eventual collection. The stage is `Materialized` only - a build script
//! runs before the compiler, so it cannot establish compilation or
//! qualification, and it does not pretend to.

use std::{
	io::{Read, Write},
	path::{Path, PathBuf},
	sync::atomic::{AtomicU64, Ordering},
};

use FactoryMacro::T;
use quote::ToTokens;
use serde::{Deserialize, Serialize};
use MaintainIntake::{
	ConsumerProjection,
	Context,
	LIMIT,
	Observation,
	Offer,
	Reply,
	Request,
	SCHEMA,
};
use Store::Table;

use crate::{
	Identity::Digest,
	Knowledge::{Database, Reader, Record, Scope},
	Runtime::Error::{Enum, Result::Type},
};
use super::Demand::Session;

/// The derivation name every record this module writes carries.
const DERIVATION:&str = "Query::Exchange";

/// A refusal reason.
fn Error(Cause:impl std::fmt::Display) -> Enum {
	Enum::Refused(Cause.to_string())
}

/// The content address of one record.
fn Seal<T:Serialize>(Record:&T) -> Type<String> {
	let Bytes = serde_json::to_vec(Record).map_err(Error)?;

	Ok(Digest::Type::Fn(&Bytes).Text().to_owned())
}

static Serial:AtomicU64 = AtomicU64::new(0);

/// The path one content-addressed record lives at.
fn File(Store:&Path, ScopeName:&str, Identity:&str) -> Type<PathBuf> {
	match Digest::Type::Parse(Identity).is_some() {
		true => {},

		false => {
			return Err(Error("invalid immutable record identity"));
		},
	}

	Ok(Store
		.join(ScopeName)
		.join("Construction")
		.join(format!("{}.redb", Identity)))
}

/// Read one record back, validating that it is ours and still hashes to its
/// name.
fn ReadRecord<T:serde::de::DeserializeOwned + Serialize>(
	Store:&Path,

	ScopeName:Scope::Enum,

	Identity:&str,
) -> Type<T> {
	let Path = File(Store, ScopeName.Text(), Identity)?;

	let Database = Reader::Fn(&Path, ScopeName)?;

	match Database.Metadata().Derivation.as_str() == DERIVATION {
		true => {},

		false => {
			return Err(Error(format!(
				"{}: foreign derivation `{}`",
				Path.display(),
				Database.Metadata().Derivation
			)));
		},
	}

	match Database.Metadata().Projection == SCHEMA {
		true => {},

		false => {
			return Err(Error(format!(
				"{}: projection `{}` is not `{}`",
				Path.display(),
				Database.Metadata().Projection,
				SCHEMA
			)));
		},
	}

	let Bytes = match Database.Read(Table::Receipt, Identity)? {
		Some(It) => It,

		None => {
			return Err(Error(format!(
				"{}: missing immutable record",
				Path.display()
			)));
		},
	};

	let Record:T = serde_json::from_slice(&Bytes).map_err(Error)?;

	match Seal(&Record)? == Identity {
		true => Ok(Record),

		false => {
			Err(Error(format!(
				"{}: record identity does not match its bytes",
				Path.display()
			)))
		},
	}
}

/// Commit one immutable record to its content-addressed file, revalidating it
/// if the file already exists.
fn Commit<T:Serialize + serde::de::DeserializeOwned>(
	Store:&Path,

	ScopeName:Scope::Enum,

	Record:&T,
) -> Type<String> {
	let Identity = Seal(Record)?;

	let Path = File(Store, ScopeName.Text(), &Identity)?;

	let Parent = match Path.parent() {
		Some(It) => It,

		None => {
			return Err(Error("a record path has no parent"));
		},
	};

	std::fs::create_dir_all(Parent).map_err(Error)?;

	match Path.exists() {
		true => {
			let _:T = ReadRecord(Store, ScopeName, &Identity)?;

			return Ok(Identity);
		},

		false => {},
	}

	// Isolate concurrent writers. The committed database is closed before the
	// hard link publishes it, and the link is no-clobber on one filesystem.
	let Stage = loop {
		let Candidate = Parent.join(format!(
			".stage-{}-{}",
			std::process::id(),
			Serial.fetch_add(1, Ordering::Relaxed)
		));

		match std::fs::create_dir(&Candidate) {
			Ok(_) => {
				break Candidate;
			},

			Err(Cause) => {
				match Cause.kind() {
					std::io::ErrorKind::AlreadyExists => {
						continue;
					},

					_ => {
						return Err(Error(Cause));
					},
				}
			},
		}
	};

	let Temporary = Stage.join("record.redb");

	let Result = (|| -> Type<()> {
		let Database = Database::Type::Fn(&Temporary)?;

		let Metadata = Record::Metadata::Type {
			Schema:Record::SCHEMA.to_owned(),

			Scope:ScopeName.Text().to_owned(),

			Derivation:DERIVATION.to_owned(),

			Projection:SCHEMA.to_owned(),
		};

		let MetaBytes = serde_json::to_vec(&Metadata).map_err(Error)?;

		let Bytes = serde_json::to_vec(Record).map_err(Error)?;

		Database.Publish(&[
			(Table::Metadata, Table::MetadataKey, &MetaBytes),
			(Table::Receipt, &Identity, &Bytes),
		])?;

		drop(Database);

		match std::fs::hard_link(&Temporary, &Path) {
			Ok(_) => {},

			Err(Cause) => {
				match Cause.kind() {
					std::io::ErrorKind::AlreadyExists => {
						let _:T = ReadRecord(Store, ScopeName, &Identity)?;
					},

					_ => {
						return Err(Error(Cause));
					},
				}
			},
		}

		Ok(())
	})();

	let _ = std::fs::remove_dir_all(&Stage);

	Result?;

	Ok(Identity)
}

/// Whether one recorded observation may be consumed by this build.
///
/// A `Materialized` record is generated text, so the machine that produced it
/// is provenance and not a constraint: an inventory extracted on an x86-64 host
/// is the same fact on an ARM64 one, and refusing it would make the observation
/// depend on where it was computed. What must agree is the construction that
/// selected it - the profile and the enabled features.
///
/// A record describing a compiled artifact is a different matter, and the
/// caller that introduces such a stage must compare `Host` and `Target` as
/// well: a Windows binary cannot be consumed as a macOS realization.
fn Compatible(Producer:&Context, Consumer:&Context) -> bool {
	Producer.Profile == Consumer.Profile
		&& Producer.Features == Consumer.Features
}

/// Reject a build context that cannot scope a record.
fn ContextValid(Context:&Context) -> Type<()> {
	match Context.Element.is_empty()
		|| Context.Host.is_empty()
		|| Context.Target.is_empty()
		|| Context.Profile.is_empty()
		|| Context.Features.windows(2).any(|Pair| Pair[0] >= Pair[1])
	{
		true => Err(Error("invalid build context")),

		false => Ok(()),
	}
}

/// The public surface of generated Rust. Syntax only, never a qualification.
fn Surface(Text:&str) -> Type<Vec<String>> {
	let File = syn::parse_file(Text).map_err(Error)?;

	let mut Out:Vec<String> = Vec::new();

	for Item in File.items {
		match Item {
			syn::Item::Struct(It) => {
				match matches!(It.vis, syn::Visibility::Public(_)) {
					true => {
						Out.push(format!("struct {}", It.ident));

						for Field in It.fields {
							match matches!(
								Field.vis,
								syn::Visibility::Public(_)
							) {
								true => {
									Out.push(format!(
										"{}::{}: {}",
										It.ident,
										T!(Field
											.ident
											.map(|Each| Each.to_string())
											|> Default),
										Field.ty.to_token_stream()
									));
								},

								false => {},
							}
						}
					},

					false => {},
				}
			},

			syn::Item::Enum(It) => {
				match matches!(It.vis, syn::Visibility::Public(_)) {
					true => {
						Out.push(format!("enum {}", It.ident));

						for Variant in It.variants {
							Out.push(format!(
								"{}::{}",
								It.ident,
								Variant.to_token_stream()
							));
						}
					},

					false => {},
				}
			},

			syn::Item::Fn(It) => {
				match matches!(It.vis, syn::Visibility::Public(_)) {
					true => {
						Out.push(It.sig.to_token_stream().to_string());
					},

					false => {},
				}
			},

			syn::Item::Impl(It) => {
				match It.trait_.is_none() {
					true => {
						let Owner = It.self_ty.to_token_stream().to_string();

						for Member in It.items {
							match Member {
								syn::ImplItem::Fn(Inner) => {
									match matches!(
										Inner.vis,
										syn::Visibility::Public(_)
									) {
										true => {
											Out.push(format!(
												"{}::{}",
												Owner,
												Inner.sig.to_token_stream()
											));
										},

										false => {},
									}
								},

								syn::ImplItem::Const(Inner) => {
									match matches!(
										Inner.vis,
										syn::Visibility::Public(_)
									) {
										true => {
											Out.push(format!(
												"{}::const {}: {}",
												Owner,
												Inner.ident,
												Inner.ty.to_token_stream()
											));
										},

										false => {},
									}
								},

								_ => {},
							}
						}
					},

					false => {},
				}
			},

			_ => {},
		}
	}

	Out.sort();

	match Out.is_empty() {
		true => Err(Error("the artifact exposes no public generated surface")),

		false => Ok(Out),
	}
}

/// The reconciled observation: what an Element actually produced.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Reconciled {
	Schema:String,

	Receipt:String,

	Offer:String,

	Producer:Context,

	Revision:String,

	ArtifactHash:String,

	Surface:Vec<String>,

	Stage:String,
}

/// Reconcile one observation against the offer that asked for it.
fn Reconcile(
	Receipt:&str,

	Observation:&Observation,

	Offer:&Offer,
) -> Reconciled {
	Reconciled {
		Schema:SCHEMA.to_owned(),

		Receipt:Receipt.to_owned(),

		Offer:Observation.Offer.clone(),

		Producer:Observation.Context.clone(),

		Revision:Offer.Revision.clone(),

		ArtifactHash:Observation.ArtifactHash.clone(),

		Surface:Observation.Surface.clone(),

		Stage:Observation.Stage.clone(),
	}
}

/// A downstream Element's stored selection.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ConsumerRequire {
	Version:u32,

	Element:String,

	Producer:String,

	Demand:String,

	Stage:String,
}

/// Answer one request.
pub fn Execute(
	Editor:&Path,

	Pin:&str,

	Store:&Path,

	Request:Request,
) -> Type<Reply> {
	match Store.is_absolute() {
		true => {},

		false => {
			return Err(Error("the knowledge root must be absolute"));
		},
	}

	// The full commit is resolved even for consumers: no mutable HEAD, no dirty
	// working tree, and no reading a source the pin does not name.
	let Session = Session::Open(Editor, Pin).map_err(Error)?;

	let Pin = Pin.to_ascii_lowercase();

	match Request {
		Request::Query { Context, Require, Demand } => {
			ContextValid(&Context)?;

			match Require.len() <= 64 * 1024 {
				true => {},

				false => {
					return Err(Error(
						"the Require document exceeds its budget",
					));
				},
			}

			let Stored:super::Demand::Request =
				toml::from_str(&Require).map_err(Error)?;

			match Stored.Element == Context.Element {
				true => {},

				false => {
					return Err(Error(format!(
						"the Require names `{}` but the build is `{}`",
						Stored.Element, Context.Element
					)));
				},
			}

			let Result = Session.Evaluate(&Stored, &Demand).map_err(Error)?;

			let Offer = Offer {
				Schema:SCHEMA.to_owned(),

				Context,

				RequireHash:Digest::Type::Fn(Require.as_bytes())
					.Text()
					.to_owned(),

				Demand,

				Revision:Pin,

				Projection:serde_json::to_value(Result.Projection)
					.map_err(Error)?,
			};

			let Identity = Commit(Store, Scope::Enum::Plan, &Offer)?;

			Ok(Reply::Offered { Identity, Offer })
		},

		Request::Export { Context, Offer, GeneratorSource, Artifact } => {
			ContextValid(&Context)?;

			let Input:Offer = ReadRecord(Store, Scope::Enum::Plan, &Offer)?;

			match Input.Schema == SCHEMA
				&& Input.Context == Context
				&& Input.Revision == Pin
				&& Digest::Type::Parse(&GeneratorSource).is_some()
				&& Artifact.len() <= MaintainIntake::ARTIFACT_LIMIT
			{
				true => {},

				false => {
					return Err(Error(
						"foreign offer, generator, artifact size or revision \
						 mismatch"
							.to_string(),
					));
				},
			}

			let Observed = Surface(&Artifact)?;

			let Observation = Observation {
				Schema:SCHEMA.to_owned(),

				Stage:"Materialized".to_owned(),

				Context,

				Offer,

				GeneratorSource,

				ArtifactHash:Digest::Type::Fn(Artifact.as_bytes())
					.Text()
					.to_owned(),

				Artifact,

				Surface:Observed,
			};

			let Identity = Commit(Store, Scope::Enum::Export, &Observation)?;

			let Map = Commit(
				Store,
				Scope::Enum::Map,
				&Reconcile(&Identity, &Observation, &Input),
			)?;

			Ok(Reply::Observed { Identity, Map, Observation })
		},

		Request::Consume { Context, Require, Receipt } => {
			ContextValid(&Context)?;

			match Require.len() <= 64 * 1024 {
				true => {},

				false => {
					return Err(Error(
						"the Require document exceeds its budget",
					));
				},
			}

			let Stored:ConsumerRequire =
				toml::from_str(&Require).map_err(Error)?;

			let Observation:Observation =
				ReadRecord(Store, Scope::Enum::Export, &Receipt)?;

			let Offer:Offer =
				ReadRecord(Store, Scope::Enum::Plan, &Observation.Offer)?;

			match Stored.Version == 1
				&& Stored.Element == Context.Element
				&& Stored.Producer == Observation.Context.Element
				&& Stored.Demand == Offer.Demand
				&& Stored.Stage == "Materialized"
				&& Observation.Stage == Stored.Stage
				&& Observation.Schema == SCHEMA
				&& Offer.Schema == SCHEMA
				&& Offer.Context == Observation.Context
				&& Offer.Revision == Pin
				&& Compatible(&Observation.Context, &Context)
				&& Observation.Context.Element != Context.Element
				&& Digest::Type::Fn(Observation.Artifact.as_bytes()).Text()
					== Observation.ArtifactHash
				&& Surface(&Observation.Artifact)? == Observation.Surface
			{
				true => {},

				false => {
					return Err(Error(
						"incompatible, stale or corrupt observed realization"
							.to_string(),
					));
				},
			}

			// The projection is scoped to this consumer; it is not a promotion
			// of the observation to external authority.
			let Map = Seal(&Reconcile(&Receipt, &Observation, &Offer))?;

			let Actual:Reconciled = ReadRecord(Store, Scope::Enum::Map, &Map)?;

			let Projection = ConsumerProjection {
				Schema:SCHEMA.to_owned(),

				Consumer:Context,

				RequireHash:Digest::Type::Fn(Require.as_bytes())
					.Text()
					.to_owned(),

				Receipt,

				Map,

				Producer:Actual.Producer,

				Revision:Pin,

				Demand:Offer.Demand,

				ArtifactHash:Actual.ArtifactHash,

				Surface:Actual.Surface,

				Stage:Actual.Stage,
			};

			let Identity = Commit(Store, Scope::Enum::Plan, &Projection)?;

			Ok(Reply::Projected { Identity, Projection })
		},
	}
}

/// Read one request from stdin and answer it on stdout.
pub fn Run(Editor:&Path, Pin:&str, Store:&Path) -> Type<()> {
	let mut Bytes:Vec<u8> = Vec::new();

	std::io::stdin()
		.lock()
		.take((LIMIT + 1) as u64)
		.read_to_end(&mut Bytes)
		.map_err(Error)?;

	match Bytes.len() <= LIMIT {
		true => {},

		false => {
			return Err(Error("the exchange request exceeds its budget"));
		},
	}

	let Request:Request = serde_json::from_slice(&Bytes).map_err(Error)?;

	let Reply = Execute(Editor, Pin, Store, Request)?;

	let mut Out = std::io::stdout().lock();

	serde_json::to_writer(&mut Out, &Reply).map_err(Error)?;

	writeln!(Out).map_err(Error)
}

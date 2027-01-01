//! # Query::Exchange::Request::Execute: answer one construction request

/// Answer one request.
///
/// # Errors
///
/// Returns an error when the knowledge root is not absolute, the pin or
/// repository cannot be opened, the Require exceeds its budget, the request or
/// record is invalid, or a record cannot be published.
pub fn Fn(
	Editor: &Path,

	Pin: &str,

	Store: &Path,

	Request: Request,
) -> ErrorResultType<Reply> {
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

			let Stored:super::super::super::Demand::Contract::Request::ContractRequestRow =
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
				Context,

				Demand,

				Projection: serde_json::to_value(Result.Projection)
					.map_err(Error)?,

				RequireHash: Digest::IdentityDigest::Fn(Require.as_bytes())
					.Text()
					.to_owned(),

				Revision: Pin,

				Schema: Schema.to_owned(),
			};

			let Identity =
				Commit(Store, Scope::KnowledgeScopeEnum::Plan, &Offer)?;

			Ok(Reply::Offered { Identity, Offer })
		},

		Request::Export { Context, Offer, GeneratorSource, Artifact } => {
			ContextValid(&Context)?;

			let Input: Offer =
				ReadRecord(Store, Scope::KnowledgeScopeEnum::Plan, &Offer)?;

			match Input.Schema == Schema
				&& Input.Context == Context
				&& Input.Revision == Pin
				&& Digest::IdentityDigest::Parse(&GeneratorSource).is_some()
				&& Artifact.len() <= ArtifactLimit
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

			let ArtifactHash = Digest::IdentityDigest::Fn(Artifact.as_bytes())
				.Text()
				.to_owned();

			let Observation = Observation {
				Artifact,

				ArtifactHash,

				Context,

				GeneratorSource,

				Offer,

				Schema: Schema.to_owned(),

				Stage: "Materialized".to_owned(),

				Surface: Observed,
			};

			let Identity =
				Commit(Store, Scope::KnowledgeScopeEnum::Export, &Observation)?;

			let Map = Commit(
				Store,
				Scope::KnowledgeScopeEnum::Map,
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

			let Stored: ConsumerRequire =
				toml::from_str(&Require).map_err(Error)?;

			let Observation: Observation =
				ReadRecord(Store, Scope::KnowledgeScopeEnum::Export, &Receipt)?;

			let Offer: Offer = ReadRecord(
				Store,
				Scope::KnowledgeScopeEnum::Plan,
				&Observation.Offer,
			)?;

			match Stored.Version == 1
				&& Stored.Element == Context.Element
				&& Stored.Producer == Observation.Context.Element
				&& Stored.Demand == Offer.Demand
				&& Stored.Stage == "Materialized"
				&& Observation.Stage == Stored.Stage
				&& Observation.Schema == Schema
				&& Offer.Schema == Schema
				&& Offer.Context == Observation.Context
				&& Offer.Revision == Pin
				&& Compatible(&Observation.Context, &Context)
				&& Observation.Context.Element != Context.Element
				&& Digest::IdentityDigest::Fn(Observation.Artifact.as_bytes())
					.Text()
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

			let Actual: super::super::Record::Reconciled::RecordReconciled =
				ReadRecord(Store, Scope::KnowledgeScopeEnum::Map, &Map)?;

			let Projection = ConsumerProjection {
				ArtifactHash: Actual.ArtifactHash,

				Consumer: Context,

				Demand: Offer.Demand,

				Map,

				Producer: Actual.Producer,

				Receipt,

				RequireHash: Digest::IdentityDigest::Fn(Require.as_bytes())
					.Text()
					.to_owned(),

				Revision: Pin,

				Schema: Schema.to_owned(),

				Stage: Actual.Stage,

				Surface: Actual.Surface,
			};

			let Identity =
				Commit(Store, Scope::KnowledgeScopeEnum::Plan, &Projection)?;

			Ok(Reply::Projected { Identity, Projection })
		},
	}
}

use std::path::Path;

use Intake::{
	Contract::{
		ArtifactLimit::Const as ArtifactLimit,
		Schema::Const as Schema,
	},
	Record::{
		ConsumerProjection::RecordConsumerProjection as ConsumerProjection,
		Observation::RecordObservation as Observation,
		Offer::RecordOffer as Offer,
		Reply::RecordReply as Reply,
		Request::RecordRequestEnum as Request,
	},
};
use Identity::Digest;
use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Knowledge::Scope;

use super::super::{
	super::Demand::Session::DemandSession as Session,
	Artifact::{
		Compatible::Fn as Compatible,
		ConsumerRequire::ArtifactConsumerRequire as ConsumerRequire,
		ContextValid::Fn as ContextValid,
		Surface::Fn as Surface,
	},
	Contract::Error::Fn as Error,
	Record::{
		Commit::Fn as Commit,
		ReadRecord::Fn as ReadRecord,
		Reconcile::Fn as Reconcile,
		Seal::Fn as Seal,
	},
};

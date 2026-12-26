//! # Query::Exchange::Record::Reconcile: reconcile one observation against the offer that asked for it

/// Reconcile one observation against the offer that asked for it.
pub(in crate::Query::Exchange) fn Fn(
	Receipt:&str,

	Observation:&Observation,

	Offer:&Offer,
) -> Reconciled {

	Reconciled {
		ArtifactHash:Observation.ArtifactHash.clone(),

		Offer:Observation.Offer.clone(),

		Producer:Observation.Context.clone(),

		Receipt:Receipt.to_owned(),

		Revision:Offer.Revision.clone(),

		Schema:Schema.to_owned(),

		Stage:Observation.Stage.clone(),

		Surface:Observation.Surface.clone(),
	}
}

use Intake::{
	Contract::Schema::Const as Schema,
	Record::{Observation::Struct as Observation, Offer::Struct as Offer},
};

use super::Reconciled::Struct as Reconciled;

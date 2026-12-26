//! # Query::Exchange::Artifact::ContextValid: reject a build context that cannot scope a record

/// Reject a build context that cannot scope a record.
pub(in crate::Query::Exchange) fn Fn(Context:&Context) -> Type<()> {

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

use Intake::Record::Context::Struct as Context;

use crate::Runtime::Error::Result::Type;

use super::super::Contract::Error::Fn as Error;

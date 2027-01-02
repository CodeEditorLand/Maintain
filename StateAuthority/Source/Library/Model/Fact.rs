//! # StateAuthority::Model::Fact: Derived fact rows

pub mod CocoonOwnership;

pub mod GateFact;

pub mod Projection;

pub mod ServiceFact;

pub mod ServiceUpstream;

use crate::Model::Fact::CocoonOwnership::Struct::Struct as CocoonOwnership;
use crate::Model::Fact::GateFact::Struct::Struct as GateFact;
use crate::Model::Fact::Projection::Struct::Struct as Projection;
use crate::Model::Fact::ServiceFact::Struct::Struct as ServiceFact;
use crate::Model::Fact::ServiceUpstream::Struct::Struct as ServiceUpstream;

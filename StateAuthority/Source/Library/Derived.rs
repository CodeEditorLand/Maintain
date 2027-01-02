//! # StateAuthority::Derived: typed redb rows, explicit-path publish and stage publish

pub(crate) mod Column;

pub mod Publish;

pub mod Publish_To;

pub mod Rows;

use crate::Derived::Column::Fn as Column;
use crate::Derived::Publish::Fn as Publish;
use crate::Derived::Publish_To::Fn as Publish_To;

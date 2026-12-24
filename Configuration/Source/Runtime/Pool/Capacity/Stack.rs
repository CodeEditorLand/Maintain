//! # Runtime::Pool::Capacity::Stack: the stack size every rayon worker gets

/// The stack size every rayon worker gets.
///
/// A parser recursing over a deeply nested source can exhaust the 2 MiB
/// default thread stack: measured on this tree, `syn` and `oxc_parser` each
/// overflowed only when the whole tree was walked on the pool. A worker stack
/// is virtual and committed lazily, so the larger reservation costs nothing
/// until it is used.
pub(in crate::Runtime::Pool) const Const:usize = 64 * 1024 * 1024;

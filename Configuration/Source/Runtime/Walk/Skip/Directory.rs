//! # Runtime::Walk::Skip::Directory::Fn: any directory a tree pass never rewrites

/// Any directory a tree pass never rewrites.
pub fn Fn(Name:&str) -> bool {

	super::Build::Fn(Name)

		|| super::Dependency::Fn(Name)

		|| super::Generated::Fn(Name)

		|| super::Cache::Fn(Name)
}

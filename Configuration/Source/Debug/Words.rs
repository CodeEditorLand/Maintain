//! # Debug::Words: print the policy fields a reader checks first
//!
//! ## Contract
//!
//! - `Fn(Resolved)`: prints the policy fields a reader checks first.
//!
//! ## Limits
//!
//! - Prints only; reads the resolved policy.

/// Print the policy fields a reader checks first.
pub(in crate::Debug) fn Fn(Resolved:&crate::Policy::MaintainPolicy) {

	println!("scope.roots\t{}", Resolved.Scope.Roots.join(", "));

	println!("scope.extra\t{}", Resolved.Scope.Extra.join(", "));

	println!("scope.exclude\t{}", Resolved.Scope.Exclude.join(", "));

	println!("dangerous.dependents\t{}", Resolved.Dangerous.Dependents);

	println!("dangerous.repos\t{}", Resolved.Dangerous.Repos.join(", "));

	println!("verify.command\t{}", Resolved.Verify.Command);

	println!("verify.timeout\t{}", Resolved.Verify.Timeout);

	println!("registry.chain\t{}", Resolved.Registry.Chain.len());
}

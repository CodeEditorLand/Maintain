//! # Derive::SkyChannel::Extract::Emit::Resolve::Resolve_Expression: The channel target an expression resolves to, when it resolves.
//!
//! ## Contract
//!
//! - `Fn`: the channel target an expression resolves to, when it resolves.
//!
//! ## Limits
//!
//! - One leaf of `Derive::SkyChannel::Extract::Emit::Resolve`; the parent
//!   module owns the shared contract.

/// The channel target an expression resolves to, when it resolves.
pub(crate) fn Fn(
	Expression:&syn::Expr,

	Scopes:&[BBTreeMap<String, Enum>],

	Consts:&BBTreeMap<String, Enum>,

	Tuples:&BBTreeMap<String, Enum>,

	Events:&[Event::Struct],
) -> Option<Enum> {
	match Expression {
		syn::Expr::Lit(_) => {
			crate::Derive::Table::Str::Fn(Expression).map(Enum::Wire)
		},

		syn::Expr::Paren(Value) => {
			Resolve_Expression(&Value.expr, Scopes, Consts, Tuples, Events)
		},

		syn::Expr::Reference(Value) => {
			Resolve_Expression(&Value.expr, Scopes, Consts, Tuples, Events)
		},

		syn::Expr::Block(Value) => {
			Value.block.stmts.last().and_then(|Each| {
				match Each {
					syn::Stmt::Expr(Expression, _) => {
						Resolve_Expression(
							Expression, Scopes, Consts, Tuples, Events,
						)
					},

					_ => None,
				}
			})
		},

		syn::Expr::Try(Value) => {
			Resolve_Expression(&Value.expr, Scopes, Consts, Tuples, Events)
		},

		syn::Expr::MethodCall(Value) => {
			match Value.method.to_string().as_str() {
				"AsStr" | "to_string" | "to_owned" => {
					Resolve_Expression(
						&Value.receiver,
						Scopes,
						Consts,
						Tuples,
						Events,
					)
				},

				_ => None,
			}
		},

		syn::Expr::Macro(Value) => Format_Expression(Value),

		syn::Expr::Tuple(Value) => {
			Value.elems.first().and_then(|Each| {
				Resolve_Expression(Each, Scopes, Consts, Tuples, Events)
			})
		},

		syn::Expr::Call(Value) => {
			let Name = match &*Value.func {
				syn::Expr::Path(Path) => {
					Path.path.segments.last().map(|Each| Each.ident.to_string())
				},

				_ => None,
			};

			match Name.as_deref() {
				Some("Some") | Some("Ok") => {
					Value.args.first().and_then(|Each| {
						Resolve_Expression(Each, Scopes, Consts, Tuples, Events)
					})
				},

				Some(Each) => Tuples.get(Each).cloned(),

				None => None,
			}
		},

		syn::Expr::Path(Value) => {
			let Segments:Vec<String> = Value
				.path
				.segments
				.iter()
				.map(|Each| Each.ident.to_string())
				.collect();

			if Segments.len() == 1 {
				return Scopes
					.iter()
					.rev()
					.find_map(|Each| Each.get(&Segments[0]).cloned())
					.or_else(|| Consts.get(&Segments[0]).cloned());
			}

			if Segments.len() >= 2 && Segments[Segments.len() - 2] == "Enum" {
				let Variant = &Segments[Segments.len() - 1];

				return Events
					.iter()
					.find(|Each| &Each.Variant == Variant)
					.map(|Each| Enum::Wire(Each.Wire.clone()));
			}

			None
		},

		syn::Expr::Match(Value) => {
			let mut Targets:Vec<Enum> = Vec::new();

			for Arm in &Value.arms {
				if matches!(&Arm.pat, syn::Pat::Guard(_)) {
					continue;
				}

				let Some(Target) = Resolve_Expression(
					&Arm.body, Scopes, Consts, Tuples, Events,
				) else {
					continue;
				};

				if Target.Sky()
					&& !Targets.iter().any(|Each| Same(Each, &Target))
				{
					Targets.push(Target);
				}
			}

			match Targets.len() {
				0 => None,

				1 => Targets.into_iter().next(),

				_ => Some(Enum::Many(Targets)),
			}
		},

		_ => None,
	}
}

use bbtree::unsync::BBTreeMap;

use crate::Derive::Channel::Project::Event;
use crate::Derive::SkyChannel::Extract::Emit::Resolve::Format_Expression::Fn as Format_Expression;
use crate::Derive::SkyChannel::Extract::Emit::Resolve::Resolve_Expression::Fn as Resolve_Expression;
use crate::Derive::SkyChannel::Extract::Emit::Resolve::Same::Fn as Same;
use crate::Derive::SkyChannel::Extract::Emit::Target::Enum;

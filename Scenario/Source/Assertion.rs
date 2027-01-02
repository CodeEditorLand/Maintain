//! # Scenario::Assertion: typed assertions and the verification outcome document
//!
//! ## Contract
//!
//! - `Assertion`: the closed typed assertion vocabulary a scenario declares
//!   under `[[Steps.Assertions]]` or passes as the `assertions` JSON argument:
//!   `equal`, `array-equal`, `multiset-equal`, `count`, `unique`,
//!   `unique-by-key`, `exists`, `absent`, `numeric-bounds` and `predicate`.
//! - `Evaluate(Actual, Assertions) -> Vec<Evidence>`: evaluates every assertion
//!   against one JSON observation and returns per-assertion evidence with the
//!   canonical `expected` and `actual` JSON values and a `pass` flag. The
//!   evaluator is the only place that decides an assertion verdict.
//! - `Evaluate_Outcome(...) -> Outcome`: wraps the evidence in one
//!   `land.verification.outcome/1` document with `scenarioId`, `stepId`,
//!   optional `observation`, `generatedAt`, `results`, `summary` and `verdict`.
//! - `Parse_List(Text) -> Result<Vec<Assertion>, String>`: parses one JSON
//!   array (or a single object) of assertions and validates every rule.
//! - `Resolve_Path`: a small read-only selector over JSON observations:
//!   dot-separated object keys, `[N]` array indexes, `[key=value]` array
//!   filters returning the matching sub-array, `[value=literal]` over primitive
//!   arrays, and JSON Pointer paths starting with `/`.
//! - `Schema_Value`, `Outcome_Schema_Value`, `JSON_Schema`: the emitted JSON
//!   Schema fragments for the scenario artifact and the standalone outcome
//!   document (`land.verification.outcome/1`).
//! - `MUST` keep `equal` an exact deep JSON equality, `array-equal` ordered,
//!   `multiset-equal` unordered with duplicate counts, and `unique` /
//!   `unique-by-key` fail on every duplicate; a missing observation never
//!   passes an assertion.
//!
//! ## Limits
//!
//! - Pure evaluation over a JSON value; it never reads a file, socket or
//!   process and never mutates the observation.
//! - Filters return arrays; use `[0]` to select the first match. Predicates are
//!   the closed operator set in `Evaluate_Predicate`; no JavaScript or
//!   regular-expression evaluation happens here.
//!
//! ## Hierarchy
//!
//! - `Rule`: the assertion enum + inherent methods; `Selector`: the private path selector enum.
//! - Row modules `Evidence`, `Outcome_Summary`, `Outcome` (Struct/Kind/Type/As_Container; Evidence and Outcome add Validate).
//! - Const leaves `Outcome_Schema`/`Assertion_Schema`; function leaves one per former function (`Parse_List`, `Evaluate`, `Evaluate_Outcome`, `Summary_Text`, ...).

pub mod Outcome_Schema;

pub mod Assertion_Schema;

pub mod Rule;

pub mod Evidence;

pub mod Outcome_Summary;

pub mod Outcome;

pub mod Parse_List;

pub mod Evaluate;

pub mod Evaluate_Outcome;

pub mod Summary_Text;

pub mod Evaluate_Rule;

pub mod Validate_Predicate;

pub mod Evaluate_Predicate;

pub mod Resolve_Optional;

pub mod Resolve_Path;

pub mod Selector;

pub mod Split_Path;

pub mod Parse_Segment;

pub mod Parse_Selector;

pub mod Unquote;

pub mod Match_Selector;

pub mod Contains_Value;

pub mod Match_Contains;

pub mod Truthy;

pub mod Type_Name;

pub mod Operand_Text;

pub mod Canonical;

pub mod Parse_Canonical;

pub mod Multiset_Equal;

pub mod Require_Path;

pub mod Schema_Value;

pub mod Outcome_Schema_Value;

pub mod JSON_Schema;


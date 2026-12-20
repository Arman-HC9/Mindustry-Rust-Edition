// port of: Arc-160.8/arc-core/src/arc/util/Nullable.java

//! Indicates that a method return or field can be null.
//!
//! Java annotation: in Rust nullability is expressed with `Option<T>`, so this is a marker type only.

/// Marker for `@Nullable`; carries no behavior.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Nullable;

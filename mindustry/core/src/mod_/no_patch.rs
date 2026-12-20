// port of: Mindustry-160.8/core/src/mindustry/mod/NoPatch.java

//! Indicates that a field cannot be edited by the content patcher (`@NoPatch`, a field or type annotation in Java).
//! Port notes: the content patcher reads the list of such fields from the class descriptors (`rt::reflect::Field`), where this
//! marker is `Field.no_patch`; the type exists to keep the 1:1 file mapping.

/// `@NoPatch`
pub struct NoPatch;

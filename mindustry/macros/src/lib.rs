//! Rust port of Mindustry's annotation processors (`Mindustry-160.8/annotations`).
//!
//! The Java processors read core's Java sources through javac and write `mindustry.gen.*` Java sources. This crate
//! does the same for the Rust port: `mindustry-core`'s `build.rs` calls [`annotations::base_processor::run`], which
//! parses core's Rust sources with `syn`, runs every processor and writes formatted Rust modules to `OUT_DIR/gen`
//! (included as `mindustry::gen_`: `gen` is reserved in Rust 2024). The Java processors' own output (`tools/java-gen.sh`) is the reference.
//!
//! Annotated items that only exist for code generation (`@Struct` classes, `@Component` classes) are Rust items
//! excluded from compilation with `#[cfg(any())]`; the generator reads them anyway.

// @generated-mods-begin
pub mod annotations;
// @generated-mods-end

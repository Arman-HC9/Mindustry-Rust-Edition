// port of: Mindustry-160.8/annotations/src/main/java/mindustry/annotations/impl/StructProcess.java

//! Generates ""value types"" classes that are packed into integer primitives of the most aproppriate size.
//! It would be nice if Java didn't make crazy hacks like this necessary.
//!
//! Port notes: a `@Struct` class is a Rust struct excluded from compilation, with Java primitive field types written
//! as Rust ones (`bool`, `i8`, `i16`, `i32`, `u16` for `char`, `f32`):
//!
//! ```ignore
//! #[cfg(any())]
//! #[struct_]
//! struct FogEventStruct { #[struct_field(16)] x: i32, ... }
//! ```
//!
//! The generated type keeps the Java API: `FogEvent::get(..)` packs, `FogEvent::x(v)` reads a field and
//! `FogEvent::set_x(v, value)` (Java's `x(v, value)` overload) writes it; `bitMaskX` constants keep their Java names.
//! Every expression reproduces the Java one, including its quirks: values are computed in `i64` (the Java expressions
//! are `long` because of the `L` literals) and narrowed at the end; a setter does not mask its value and a `float`
//! field is sign-extended (`(long)Float.floatToIntBits(f) << n`), so negative values spill over the bits above the
//! field exactly as in Java.

use proc_macro2::{Literal, TokenStream};
use quote::{format_ident, quote};

use crate::annotations::base_processor::{BaseProcessor, ProcessingEnv};
use crate::annotations::util::selement::{java_name, Selement, Svar};

pub struct StructProcess;

/// A Java primitive kind of a struct field or struct type.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Boolean,
    Byte,
    Short,
    Char,
    Int,
    Float,
    Long,
}

impl Kind {
    fn of_rust(ty: &str) -> Option<Kind> {
        Some(match ty {
            "bool" => Kind::Boolean,
            "i8" => Kind::Byte,
            "i16" => Kind::Short,
            "u16" => Kind::Char,
            "i32" => Kind::Int,
            "f32" => Kind::Float,
            "i64" => Kind::Long,
            _ => return None,
        })
    }

    fn rust(self) -> TokenStream {
        match self {
            Kind::Boolean => quote!(bool),
            Kind::Byte => quote!(i8),
            Kind::Short => quote!(i16),
            Kind::Char => quote!(u16),
            Kind::Int => quote!(i32),
            Kind::Float => quote!(f32),
            Kind::Long => quote!(i64),
        }
    }
}

impl BaseProcessor for StructProcess {
    fn process(&mut self, env: &ProcessingEnv) -> Result<(), String> {
        for elem in env.types(crate::annotations::annotations::STRUCT) {
            let name = elem.name();
            if !name.ends_with("Struct") {
                env.err_at("All classes annotated with @Struct must have their class names end in 'Struct'.", &elem);
                continue;
            }
            let struct_name = &name[..name.len() - "Struct".len()];
            match generate(struct_name, &elem.fields()) {
                Ok(code) => env.write(struct_name, code)?,
                Err(e) => env.err_at(e, &elem),
            }
        }
        Ok(())
    }
}

/// Builds the packed type `struct_name` from the struct fields.
pub fn generate(struct_name: &str, variables: &[Svar]) -> Result<TokenStream, String> {
    let struct_param = format_ident!("{}", struct_name.to_lowercase());
    let struct_size: i32 = variables.iter().map(var_size).collect::<Result<Vec<_>, _>>()?.iter().sum();
    let struct_total_size = if struct_size <= 8 {
        8
    } else if struct_size <= 16 {
        16
    } else if struct_size <= 32 {
        32
    } else {
        64
    };

    if variables.is_empty() {
        return Err("making a struct with no fields is utterly pointles.".into());
    }

    //obtain type which will be stored
    let struct_kind = type_for_size(struct_size)?;
    let struct_type = struct_kind.rust();
    // `s >>> n`: an int-or-smaller struct is promoted to int (sign-extended) and shifted on 32 bits
    let ushr = |off: i32| -> TokenStream {
        let off = Literal::i32_unsuffixed(off);
        if struct_kind == Kind::Long {
            quote!((((#struct_param as u64) >> #off) as i64))
        } else {
            quote!(((((#struct_param as i32) as u32) >> #off) as i64))
        }
    };

    let mut methods = Vec::new();
    let mut constants = Vec::new();
    let mut cons = Vec::new();
    let mut params = Vec::new();
    let mut doc = format!("Bits used: {struct_size} / {struct_total_size}\n");

    let mut offset = 0;
    for var in variables {
        let size = var_size(var)?;
        let kind = field_kind(var)?;
        let var_type = kind.rust();
        let var_name = format_ident!("{}", var.name());
        let java = java_name(&var.name());
        let setter = format_ident!("set_{}", var.name().trim_start_matches("r#"));
        let is_bool = kind == Kind::Boolean;
        let off = Literal::i32_unsuffixed(offset);
        let off_mask = bit_string(offset, size, struct_total_size);
        let mask = bit_string(0, size, struct_total_size);

        //add val param to constructor
        params.push(quote!(#var_name: #var_type));

        //field for offset
        let mask_name = format_ident!("bitMask{}", capitalize(&java));
        let mask_value = if is_bool { quote!((1i64 << #off) as #struct_type) } else { quote!(#off_mask as #struct_type) };
        constants.push(quote!(pub const #mask_name: #struct_type = #mask_value;));

        //[getter]
        let shifted = ushr(offset);
        let getter_body = if is_bool {
            //bools: single bit, is simplified
            quote!(((#struct_param as i64) & (1i64 << #off)) != 0)
        } else if kind == Kind::Float {
            //floats: need conversion
            quote!(arc_core::rt::java::int_bits_to_float((#shifted & #mask) as i32))
        } else {
            //bytes, shorts, chars, ints
            quote!((#shifted & #mask) as #var_type)
        };

        //[setter] + [constructor building]
        let setter_body = if is_bool {
            cons.push(quote!((if #var_name { 1i64 << #off } else { 0 })));
            //bools: single bit, needs special case to clear things
            quote! {
                if value {
                    ((#struct_param as i64) | (1i64 << #off)) as #struct_type
                } else {
                    ((#struct_param as i64) & !(1i64 << #off)) as #struct_type
                }
            }
        } else if kind == Kind::Float {
            cons.push(quote!((((arc_core::rt::java::float_to_int_bits(#var_name) as #struct_type) as i64) << #off)));
            //floats: need conversion
            quote!((((#struct_param as i64) & !#off_mask) | (((arc_core::rt::java::float_to_int_bits(value) as #struct_type) as i64) << #off)) as #struct_type)
        } else {
            cons.push(quote!(((((#var_name as #struct_type) as i64) << #off) & #off_mask)));
            //bytes, shorts, chars, ints
            quote!((((#struct_param as i64) & !#off_mask) | (((value as #struct_type) as i64) << #off)) as #struct_type)
        };

        doc.push_str(&format!("<br>  {java} [{offset}..{}]\n", size + offset));

        let getter_doc = format!("`{java}({} {})`", java_type(struct_kind), struct_name.to_lowercase());
        let setter_doc = format!("`{java}({} {}, {} value)`", java_type(struct_kind), struct_name.to_lowercase(), java_type(kind));
        //add finished methods
        methods.push(quote! {
            #[doc = #getter_doc]
            pub fn #var_name(#struct_param: #struct_type) -> #var_type {
                #getter_body
            }

            #[doc = #setter_doc]
            pub fn #setter(#struct_param: #struct_type, value: #var_type) -> #struct_type {
                #setter_body
            }
        });

        offset += size;
    }

    let struct_ident = format_ident!("{}", struct_name);
    let doc = doc.trim_end().to_string();
    Ok(quote! {
        #[doc = #doc]
        pub struct #struct_ident;

        #[allow(clippy::all, unused_parens, non_upper_case_globals)]
        impl #struct_ident {
            #(#constants)*

            #(#methods)*

            pub fn get(#(#params),*) -> #struct_type {
                (#(#cons)|*) as #struct_type
            }
        }
    })
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

fn java_type(kind: Kind) -> &'static str {
    match kind {
        Kind::Boolean => "boolean",
        Kind::Byte => "byte",
        Kind::Short => "short",
        Kind::Char => "char",
        Kind::Int => "int",
        Kind::Float => "float",
        Kind::Long => "long",
    }
}

/// `bitString(int offset, int size, int totalSize)` (and `bitString(size, totalSize)` with offset 0): the mask as a
/// `0b...` literal of `totalSize` digits, read as a Java `long`.
fn bit_string(offset: i32, size: i32, total_size: i32) -> TokenStream {
    let mut builder = String::new();
    for _ in 0..offset {
        builder.push('0');
    }
    for _ in 0..size {
        builder.push('1');
    }
    for _ in 0..(total_size - size - offset) {
        builder.push('0');
    }
    let bits: String = builder.chars().rev().collect();
    let lit: TokenStream = format!("0b{bits}_u64").parse().unwrap();
    quote!((#lit as i64))
}

fn field_kind(var: &Svar) -> Result<Kind, String> {
    let ty = var.type_string();
    match Kind::of_rust(&ty) {
        Some(k) => Ok(k),
        None => Err(format!("All struct fields must be primitives: {}", var.name())),
    }
}

/// `varSize(Svar var)`: in bits.
fn var_size(var: &Svar) -> Result<i32, String> {
    let kind = field_kind(var)?;
    let an = var.annotation(crate::annotations::annotations::STRUCT_FIELD);
    if kind == Kind::Boolean && an.as_ref().is_some_and(|a| a.int("value", 0) != 1) {
        return Err("Booleans can only be one bit long... why would you do this?".into());
    }
    if kind == Kind::Float && an.as_ref().is_some_and(|a| a.int("value", 0) != 32) {
        return Err("Float size can't be changed. Very sad.".into());
    }
    match an {
        None => type_size(kind),
        Some(a) => Ok(a.int("value", 0) as i32),
    }
}

/// `typeForSize(int size)`
fn type_for_size(size: i32) -> Result<Kind, String> {
    if size <= 8 {
        Ok(Kind::Byte)
    } else if size <= 16 {
        Ok(Kind::Short)
    } else if size <= 32 {
        Ok(Kind::Int)
    } else if size <= 64 {
        Ok(Kind::Long)
    } else {
        Err(format!("Too many fields, must fit in 64 bits. Curent size: {size}"))
    }
}

/// returns a type's element size in bits. (`typeSize(TypeKind kind)`)
fn type_size(kind: Kind) -> Result<i32, String> {
    match kind {
        Kind::Boolean => Ok(1),
        Kind::Byte => Ok(8),
        Kind::Short => Ok(16),
        Kind::Float | Kind::Char | Kind::Int => Ok(32),
        Kind::Long => Err("Invalid type kind: LONG. Note that doubles and longs are not supported.".into()),
    }
}

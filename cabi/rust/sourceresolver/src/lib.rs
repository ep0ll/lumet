//! Generated Rust bindings for the Go package.
#![allow(non_camel_case_types, non_snake_case, dead_code)]

use std::ffi::{c_char, c_void};

#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct Handle(pub u64);
pub type AbiResult<T> = std::result::Result<T, Handle>;

mod support;
pub use support::{AbiError, AbiString, Result};

pub mod imageresolver;
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct ImageMetaResolver(pub Handle);
pub mod types;
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct MetaResolver(pub Handle);

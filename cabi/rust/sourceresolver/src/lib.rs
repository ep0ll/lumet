//! Generated Rust bindings for the Go package.
#![allow(non_camel_case_types, non_snake_case, dead_code)]

use std::ffi::{c_char, c_void};

#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct Handle(pub u64);
impl Handle { pub const fn raw(self) -> u64 { self.0 } }
pub trait HandleValue { fn raw(&self) -> u64; }

pub type AbiResult<T> = std::result::Result<T, Handle>;

mod support;
pub use support::{Error, AbiString, Result};
pub(crate) use support::Error as AbiError;

pub mod imageresolver;
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct ImageMetaResolver(pub Handle);
impl HandleValue for ImageMetaResolver { fn raw(&self) -> u64 { self.0.raw() } }
pub mod types;
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct MetaResolver(pub Handle);
impl HandleValue for MetaResolver { fn raw(&self) -> u64 { self.0.raw() } }
pub mod interop;

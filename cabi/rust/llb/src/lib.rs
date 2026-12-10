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

pub mod api;
pub mod r#async;
pub mod definition;
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct DefinitionOp(pub Handle);
impl HandleValue for DefinitionOp { fn raw(&self) -> u64 { self.0.raw() } }
pub mod diff;
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct DiffOp(pub Handle);
impl HandleValue for DiffOp { fn raw(&self) -> u64 { self.0.raw() } }
pub mod exec;
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct CDIDeviceOption(pub Handle);
impl HandleValue for CDIDeviceOption { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct ExecOp(pub Handle);
impl HandleValue for ExecOp { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct ExecState(pub Handle);
impl HandleValue for ExecState { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct RunOption(pub Handle);
impl HandleValue for RunOption { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct SSHOption(pub Handle);
impl HandleValue for SSHOption { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct SecretOption(pub Handle);
impl HandleValue for SecretOption { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct StateOption(pub Handle);
impl HandleValue for StateOption { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct TmpfsOption(pub Handle);
impl HandleValue for TmpfsOption { fn raw(&self) -> u64 { self.0.raw() } }
pub mod fileop;
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct ChmodOpt(pub Handle);
impl HandleValue for ChmodOpt { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct ChownOpt(pub Handle);
impl HandleValue for ChownOpt { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct ChownOption(pub Handle);
impl HandleValue for ChownOption { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct CopyInfo(pub Handle);
impl HandleValue for CopyInfo { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct CopyOption(pub Handle);
impl HandleValue for CopyOption { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct CreatedTime(pub Handle);
impl HandleValue for CreatedTime { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct FileAction(pub Handle);
impl HandleValue for FileAction { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct FileOp(pub Handle);
impl HandleValue for FileOp { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct MkdirInfo(pub Handle);
impl HandleValue for MkdirInfo { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct MkdirOption(pub Handle);
impl HandleValue for MkdirOption { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct MkfileInfo(pub Handle);
impl HandleValue for MkfileInfo { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct MkfileOption(pub Handle);
impl HandleValue for MkfileOption { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct RmInfo(pub Handle);
impl HandleValue for RmInfo { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct RmOption(pub Handle);
impl HandleValue for RmOption { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct SymlinkInfo(pub Handle);
impl HandleValue for SymlinkInfo { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct SymlinkOption(pub Handle);
impl HandleValue for SymlinkOption { fn raw(&self) -> u64 { self.0.raw() } }
pub mod marshal;
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct Definition(pub Handle);
impl HandleValue for Definition { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct MarshalCacheInstance(pub Handle);
impl HandleValue for MarshalCacheInstance { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct MarshalCache(pub Handle);
impl HandleValue for MarshalCache { fn raw(&self) -> u64 { self.0.raw() } }
pub mod merge;
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct MergeOp(pub Handle);
impl HandleValue for MergeOp { fn raw(&self) -> u64 { self.0.raw() } }
pub mod meta;
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct EnvList(pub Handle);
impl HandleValue for EnvList { fn raw(&self) -> u64 { self.0.raw() } }
pub mod passthrough;
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct PassthroughOp(pub Handle);
impl HandleValue for PassthroughOp { fn raw(&self) -> u64 { self.0.raw() } }
pub mod resolver;
pub mod source;
pub mod platform;
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct AuthOption(pub Handle);
impl HandleValue for AuthOption { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct FileInfoOption(pub Handle);
impl HandleValue for FileInfoOption { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct GitBundleOption(pub Handle);
impl HandleValue for GitBundleOption { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct GitOption(pub Handle);
impl HandleValue for GitOption { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct HTTPOption(pub Handle);
impl HandleValue for HTTPOption { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct ImageBlobOption(pub Handle);
impl HandleValue for ImageBlobOption { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct ImageOption(pub Handle);
impl HandleValue for ImageOption { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct LocalOption(pub Handle);
impl HandleValue for LocalOption { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct OCILayoutOption(pub Handle);
impl HandleValue for OCILayoutOption { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct ResolveMode(pub Handle);
impl HandleValue for ResolveMode { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct SourceOp(pub Handle);
impl HandleValue for SourceOp { fn raw(&self) -> u64 { self.0.raw() } }
pub mod sourcemap;
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct SourceMap(pub Handle);
impl HandleValue for SourceMap { fn raw(&self) -> u64 { self.0.raw() } }
pub mod state;
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct ConstraintsOpt(pub Handle);
impl HandleValue for ConstraintsOpt { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct OpMetadata(pub Handle);
impl HandleValue for OpMetadata { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct Output(pub Handle);
impl HandleValue for Output { fn raw(&self) -> u64 { self.0.raw() } }
pub trait OutputLike: HandleValue {}
impl OutputLike for Output {}
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct State(pub Handle);
impl HandleValue for State { fn raw(&self) -> u64 { self.0.raw() } }
#[repr(transparent)] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct Vertex(pub Handle);
impl HandleValue for Vertex { fn raw(&self) -> u64 { self.0.raw() } }
pub trait VertexLike: HandleValue {}
impl VertexLike for Vertex {}
pub mod interop;

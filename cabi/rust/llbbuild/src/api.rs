//! Handwritten, typed façade over the generated `llbbuild` ABI.

use std::ffi::{c_char, CStr, CString, NulError};
use std::marker::PhantomData;

use crate::{llbbuild as raw, AbiError, Handle, Result};

unsafe extern "C" {
    fn llb_llbbuild_handle_free(handle: u64);
    fn llb_llbbuild_error_string(error: u64) -> *mut c_char;
    fn llb_llbbuild_string_free(value: *mut c_char);
    fn llb_llbbuild_context_background() -> u64;
    fn llb_llbbuild_context_todo() -> u64;
}

/// An owned handle in the Go ABI runtime.
///
/// The type parameter prevents accidentally passing one kind of ABI value where
/// another is expected. Handles returned by the C ABI are released on drop.
#[repr(transparent)]
#[derive(Debug)]
pub struct OwnedHandle<T> {
    handle: Handle,
    _kind: PhantomData<fn() -> T>,
}

impl<T> OwnedHandle<T> {
    pub fn from_raw(raw: u64) -> Result<Self> {
        Self::from_raw_named(raw, "handle")
    }

    fn from_raw_named(raw: u64, kind: &'static str) -> Result<Self> {
        if raw == 0 {
            Err(AbiError::new(format!(
                "llbbuild returned a null {kind} handle"
            )))
        } else {
            Ok(Self {
                handle: Handle(raw),
                _kind: PhantomData,
            })
        }
    }

    /// Construct an owned value from a handle created by the matching C ABI.
    ///
    /// # Safety
    /// `handle` must be a live handle of the type represented by `T`, owned by
    /// the caller, and must not be released elsewhere after this call.
    pub unsafe fn from_handle(handle: Handle) -> Result<Self> {
        Self::from_raw(handle.0)
    }

    pub fn handle(&self) -> Handle {
        self.handle
    }
    pub fn raw(&self) -> u64 {
        self.handle.0
    }

    pub fn into_handle(self) -> Handle {
        let handle = self.handle;
        std::mem::forget(self);
        handle
    }
}

impl<T> Drop for OwnedHandle<T> {
    fn drop(&mut self) {
        unsafe { llb_llbbuild_handle_free(self.raw()) }
    }
}

#[derive(Debug)]
pub enum BuildOptionKind {}
#[derive(Debug)]
pub enum StateOptionKind {}
#[derive(Debug)]
pub enum OutputKind {}
#[derive(Debug)]
pub enum VertexKind {}
#[derive(Debug)]
pub enum ConstraintsOptKind {}
#[derive(Debug)]
pub enum ContextKind {}

#[repr(transparent)]
#[derive(Debug)]
pub struct BuildOption(OwnedHandle<BuildOptionKind>);
#[repr(transparent)]
#[derive(Debug)]
pub struct StateOption(OwnedHandle<StateOptionKind>);
#[repr(transparent)]
#[derive(Debug)]
pub struct Vertex(OwnedHandle<VertexKind>);
#[repr(transparent)]
#[derive(Debug)]
pub struct Context(OwnedHandle<ContextKind>);

macro_rules! borrowed_handle {
    ($name:ident) => {
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
        pub struct $name(pub Handle);
        impl $name {
            pub const fn from_raw(raw: u64) -> Self {
                Self(Handle(raw))
            }
            pub const fn raw(self) -> u64 {
                self.0 .0
            }
            pub const fn is_null(self) -> bool {
                self.raw() == 0
            }
        }
    };
}

borrowed_handle!(Output);
borrowed_handle!(ConstraintsOpt);

impl BuildOption {
    pub fn raw(&self) -> u64 {
        self.0.raw()
    }
    pub fn handle(&self) -> Handle {
        self.0.handle()
    }
}
impl StateOption {
    pub fn raw(&self) -> u64 {
        self.0.raw()
    }
    pub fn handle(&self) -> Handle {
        self.0.handle()
    }
}
impl Vertex {
    pub fn raw(&self) -> u64 {
        self.0.raw()
    }
    pub fn handle(&self) -> Handle {
        self.0.handle()
    }
}
impl Context {
    pub fn raw(&self) -> u64 {
        self.0.raw()
    }
    pub fn handle(&self) -> Handle {
        self.0.handle()
    }
}
impl BuildOption {
    pub fn into_handle(self) -> Handle {
        self.0.into_handle()
    }
}

fn option_args(options: &[BuildOption]) -> (*const u64, i64) {
    if options.is_empty() {
        (std::ptr::null(), 0)
    } else {
        (options.as_ptr().cast(), options.len() as i64)
    }
}

fn abi_string(value: &str) -> std::result::Result<CString, NulError> {
    CString::new(value)
}

/// Return the text stored in an ABI error handle, releasing both allocations.
pub fn error_string(error: Handle) -> Option<String> {
    if error.0 == 0 {
        return None;
    }
    unsafe {
        let value = llb_llbbuild_error_string(error.0);
        if value.is_null() {
            return None;
        }
        let message = CStr::from_ptr(value).to_string_lossy().into_owned();
        llb_llbbuild_string_free(value);
        Some(message)
    }
}

/// Convert and release a Go runtime error handle.
pub fn error_from_handle(error: Handle) -> AbiError {
    let message = error_string(error).unwrap_or_else(|| "unknown Go error".to_owned());
    handle_free(error);
    AbiError::new(message)
}

/// Release a raw handle returned by this ABI.
pub fn handle_free(handle: Handle) {
    if handle.0 != 0 {
        unsafe { llb_llbbuild_handle_free(handle.0) }
    }
}

pub fn build(options: &[BuildOption]) -> Result<StateOption> {
    let (ptr, len) = option_args(options);
    let handle = unsafe { raw::llb_llbbuild_Build(ptr, len) };
    Ok(StateOption(OwnedHandle::from_raw_named(
        handle,
        "StateOption",
    )?))
}

pub fn new_build_op(source: &Output, options: &[BuildOption]) -> Result<Vertex> {
    let (ptr, len) = option_args(options);
    let handle = unsafe { raw::llb_llbbuild_NewBuildOp(source.raw(), ptr, len) };
    Ok(Vertex(OwnedHandle::from_raw_named(handle, "Vertex")?))
}

pub fn with_constraints(constraints: &ConstraintsOpt) -> Result<BuildOption> {
    let handle = unsafe { raw::llb_llbbuild_WithConstraints(constraints.raw()) };
    Ok(BuildOption(OwnedHandle::from_raw_named(
        handle,
        "BuildOption",
    )?))
}

pub fn with_filename(filename: &str) -> Result<BuildOption> {
    let filename = abi_string(filename)
        .map_err(|e| AbiError::new(format!("filename contains an interior NUL: {e}")))?;
    let handle = unsafe { raw::llb_llbbuild_WithFilename(filename.as_ptr().cast_mut()) };
    Ok(BuildOption(OwnedHandle::from_raw_named(
        handle,
        "BuildOption",
    )?))
}

pub fn context_background() -> Result<Context> {
    Ok(Context(OwnedHandle::from_raw_named(
        unsafe { llb_llbbuild_context_background() },
        "Context",
    )?))
}

pub fn context_todo() -> Result<Context> {
    Ok(Context(OwnedHandle::from_raw_named(
        unsafe { llb_llbbuild_context_todo() },
        "Context",
    )?))
}

pub fn Build(options: &[BuildOption]) -> Result<StateOption> {
    build(options)
}
pub fn NewBuildOp(source: &Output, options: &[BuildOption]) -> Result<Vertex> {
    new_build_op(source, options)
}
pub fn WithConstraints(constraints: &ConstraintsOpt) -> Result<BuildOption> {
    with_constraints(constraints)
}
pub fn WithFilename(filename: &str) -> Result<BuildOption> {
    with_filename(filename)
}

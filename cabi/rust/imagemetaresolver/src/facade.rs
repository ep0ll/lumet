//! Typed, ownership-aware façade over the generated imagemetaresolver ABI.

use std::{
    ffi::{c_char, CStr},
    marker::PhantomData,
};

use crate::{resolver, AbiError, Handle, Result};

unsafe extern "C" {
    fn llb_imagemetaresolver_handle_free(handle: u64);
    fn llb_imagemetaresolver_string_free(value: *mut c_char);
    fn llb_imagemetaresolver_error_string(error: u64) -> *mut c_char;
    fn llb_imagemetaresolver_context_background() -> u64;
    fn llb_imagemetaresolver_context_todo() -> u64;
}

/// A handle owned by this Rust value and released on drop.
#[repr(transparent)]
#[derive(Debug)]
pub struct OwnedHandle<T = ()> {
    handle: Handle,
    _type: PhantomData<T>,
}

impl<T> OwnedHandle<T> {
    pub fn from_raw(raw: u64) -> Result<Self> {
        if raw == 0 {
            return Err(AbiError::new("Go returned a null handle"));
        }
        Ok(Self {
            handle: Handle(raw),
            _type: PhantomData,
        })
    }
    pub unsafe fn from_raw_unchecked(raw: u64) -> Self {
        Self {
            handle: Handle(raw),
            _type: PhantomData,
        }
    }
    pub fn raw(&self) -> u64 {
        self.handle.0
    }
    pub fn as_handle(&self) -> Handle {
        self.handle
    }
    pub fn into_raw(self) -> u64 {
        let raw = self.raw();
        std::mem::forget(self);
        raw
    }
}
impl<T> Drop for OwnedHandle<T> {
    fn drop(&mut self) {
        if self.raw() != 0 {
            unsafe { llb_imagemetaresolver_handle_free(self.raw()) }
        }
    }
}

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

/// A platform handle produced by another C ABI package.
borrowed_handle!(Platform);
/// A context handle. Contexts created by `background` and `todo` are owned.
borrowed_handle!(Context);
/// A Go `llb.ImageMetaResolverOpt` function value.
borrowed_handle!(ImageMetaResolverOpt);
/// A Go `llb.ImageOption` function value.
borrowed_handle!(ImageOption);
/// A Go `llb.ImageMetaResolver` interface value.
borrowed_handle!(ImageMetaResolver);

pub trait ImageMetaResolverOptAdapter {
    fn raw(&self) -> u64;
}
impl ImageMetaResolverOptAdapter for ImageMetaResolverOpt {
    fn raw(&self) -> u64 {
        ImageMetaResolverOpt::raw(*self)
    }
}
impl ImageMetaResolverOptAdapter for &ImageMetaResolverOpt {
    fn raw(&self) -> u64 {
        (*self).raw()
    }
}
impl ImageMetaResolverOptAdapter for OwnedHandle<ImageMetaResolverOpt> {
    fn raw(&self) -> u64 {
        self.raw()
    }
}
impl ImageMetaResolverOptAdapter for &OwnedHandle<ImageMetaResolverOpt> {
    fn raw(&self) -> u64 {
        (*self).raw()
    }
}

pub trait ImageOptionAdapter {
    fn image_option(&self) -> ImageOption;
}
impl ImageOptionAdapter for ImageOption {
    fn image_option(&self) -> ImageOption {
        *self
    }
}
impl ImageOptionAdapter for OwnedHandle<ImageOption> {
    fn image_option(&self) -> ImageOption {
        ImageOption::from_raw(self.raw())
    }
}

pub fn error_from_handle(raw: u64) -> AbiError {
    if raw == 0 {
        return AbiError::new("unknown Go error");
    }
    let ptr = unsafe { llb_imagemetaresolver_error_string(raw) };
    let message = if ptr.is_null() {
        "unknown Go error".to_owned()
    } else {
        unsafe { CStr::from_ptr(ptr).to_string_lossy().into_owned() }
    };
    if !ptr.is_null() {
        unsafe { llb_imagemetaresolver_string_free(ptr) }
    }
    unsafe { llb_imagemetaresolver_handle_free(raw) };
    AbiError::new(message)
}

pub fn with_default() -> Result<OwnedHandle<ImageOption>> {
    OwnedHandle::from_raw(unsafe { resolver::llb_imagemetaresolver_Get_WithDefault() })
}
pub fn default() -> Result<OwnedHandle<ImageMetaResolver>> {
    OwnedHandle::from_raw(unsafe { resolver::llb_imagemetaresolver_Default() })
}
pub fn new<I, O>(options: I) -> Result<OwnedHandle<ImageMetaResolver>>
where
    I: IntoIterator<Item = O>,
    O: ImageMetaResolverOptAdapter,
{
    let handles: Vec<u64> = options.into_iter().map(|option| option.raw()).collect();
    OwnedHandle::from_raw(unsafe {
        resolver::llb_imagemetaresolver_New(handles.as_ptr(), handles.len() as i64)
    })
}
pub fn with_default_platform(platform: Platform) -> Result<OwnedHandle<ImageMetaResolverOpt>> {
    OwnedHandle::from_raw(unsafe {
        resolver::llb_imagemetaresolver_WithDefaultPlatform(platform.raw())
    })
}

impl Context {
    pub fn background() -> Result<OwnedHandle<Self>> {
        OwnedHandle::from_raw(unsafe { llb_imagemetaresolver_context_background() })
    }
    pub fn todo() -> Result<OwnedHandle<Self>> {
        OwnedHandle::from_raw(unsafe { llb_imagemetaresolver_context_todo() })
    }
}

pub fn context_background() -> Result<OwnedHandle<Context>> {
    Context::background()
}
pub fn context_todo() -> Result<OwnedHandle<Context>> {
    Context::todo()
}

#[allow(non_snake_case)]
pub fn WithDefault() -> Result<OwnedHandle<ImageOption>> {
    with_default()
}
#[allow(non_snake_case)]
pub fn Default() -> Result<OwnedHandle<ImageMetaResolver>> {
    default()
}
#[allow(non_snake_case)]
pub fn New<I, O>(options: I) -> Result<OwnedHandle<ImageMetaResolver>>
where
    I: IntoIterator<Item = O>,
    O: ImageMetaResolverOptAdapter,
{
    new(options)
}
#[allow(non_snake_case)]
pub fn WithDefaultPlatform(platform: Platform) -> Result<OwnedHandle<ImageMetaResolverOpt>> {
    with_default_platform(platform)
}

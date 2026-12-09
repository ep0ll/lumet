//! Typed, ownership-aware façade over the generated sourceresolver ABI.
//!
//! The files in `imageresolver.rs` and `types.rs` are intentionally just raw
//! declarations.  This module is the safe(ish) boundary used by Rust code:
//! handles crossing the ABI are explicit, returned handles are owned, and Go
//! errors are converted to ordinary Rust errors.

use std::{
    ffi::{c_char, c_void, CStr, CString},
    marker::PhantomData,
    ptr,
};

use prost::Message;
use solver::proto::pb;

use crate::{imageresolver, types, AbiError, Handle, Result};

unsafe extern "C" {
    fn llb_sourceresolver_handle_free(handle: u64);
    fn llb_sourceresolver_string_free(value: *mut c_char);
    fn llb_sourceresolver_error_string(error: u64) -> *mut c_char;
    fn llb_sourceresolver_context_background() -> u64;
    fn llb_sourceresolver_context_todo() -> u64;
}

/// A handle which is owned by this Rust value and released on drop.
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

    /// Take ownership of a handle returned by the C ABI.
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
            unsafe { llb_sourceresolver_handle_free(self.raw()) }
        }
    }
}

/// A borrowed context handle.  Contexts returned by [`Context::background`]
/// and [`Context::todo`] are owned and should normally be kept in an
/// [`OwnedHandle`].
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Context(pub Handle);

impl Context {
    pub fn background() -> Result<OwnedHandle<Self>> {
        OwnedHandle::from_raw(unsafe { llb_sourceresolver_context_background() })
    }
    pub fn todo() -> Result<OwnedHandle<Self>> {
        OwnedHandle::from_raw(unsafe { llb_sourceresolver_context_todo() })
    }
    pub fn raw(self) -> u64 {
        self.0 .0
    }
}

macro_rules! borrowed_handle {
    ($name:ident) => {
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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

borrowed_handle!(Opt);
borrowed_handle!(SourceOp);
borrowed_handle!(MetaResponse);
borrowed_handle!(Digest);
borrowed_handle!(Bytes);

/// Encode a solver protobuf value for a byte-oriented ABI bridge.
pub fn encode_proto<M: Message>(value: &M) -> Vec<u8> {
    value.encode_to_vec()
}

/// Decode a solver protobuf value received from a byte-oriented ABI bridge.
pub fn decode_proto<M: Message + Default>(bytes: &[u8]) -> Result<M> {
    M::decode(bytes).map_err(|e| AbiError::new(format!("invalid protobuf: {e}")))
}

/// Convenience aliases for the protobufs most commonly passed to this ABI.
pub type SourceOpProto = pb::SourceOp;
pub type PlatformProto = pb::Platform;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct ResolverType(pub i64);

impl ResolverType {
    pub fn oci_layout() -> Self {
        Self(unsafe { types::llb_sourceresolver_Get_ResolverTypeOCILayout() })
    }
    pub fn registry() -> Self {
        Self(unsafe { types::llb_sourceresolver_Get_ResolverTypeRegistry() })
    }
    pub fn raw(self) -> i64 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct ResolveHTTPChecksumAlgo(pub i64);

impl ResolveHTTPChecksumAlgo {
    pub fn sha256() -> Self {
        Self(unsafe { types::llb_sourceresolver_Get_ResolveHTTPChecksumAlgoSHA256() })
    }
    pub fn sha384() -> Self {
        Self(unsafe { types::llb_sourceresolver_Get_ResolveHTTPChecksumAlgoSHA384() })
    }
    pub fn sha512() -> Self {
        Self(unsafe { types::llb_sourceresolver_Get_ResolveHTTPChecksumAlgoSHA512() })
    }
    pub fn raw(self) -> i64 {
        self.0
    }
}

fn abi_error(handle: u64) -> AbiError {
    if handle == 0 {
        return AbiError::new("unknown Go error");
    }
    unsafe {
        let ptr = llb_sourceresolver_error_string(handle);
        let message = if ptr.is_null() {
            "unknown Go error".to_owned()
        } else {
            let text = CStr::from_ptr(ptr).to_string_lossy().into_owned();
            llb_sourceresolver_string_free(ptr);
            text
        };
        llb_sourceresolver_handle_free(handle);
        AbiError::new(message)
    }
}

fn take_c_string(ptr: *mut c_char) -> Result<String> {
    if ptr.is_null() {
        return Err(AbiError::new("Go returned a null string"));
    }
    unsafe {
        let result = CStr::from_ptr(ptr).to_string_lossy().into_owned();
        llb_sourceresolver_string_free(ptr);
        Ok(result)
    }
}

impl crate::MetaResolver {
    pub fn from_raw(raw: u64) -> Self {
        Self(Handle(raw))
    }
    pub fn raw(&self) -> u64 {
        (self.0).0
    }

    pub fn resolve_source_metadata(
        &self,
        ctx: Context,
        op: SourceOp,
        opt: Opt,
    ) -> Result<OwnedHandle<MetaResponse>> {
        let mut error = 0;
        let response = unsafe {
            types::llb_sourceresolver_MetaResolver_ResolveSourceMetadata(
                self.raw(),
                ctx.raw(),
                op.raw(),
                opt.raw(),
                &mut error,
            )
        };
        if error != 0 {
            return Err(abi_error(error));
        }
        OwnedHandle::from_raw(response)
    }
}

#[derive(Debug)]
pub struct ImageConfig {
    pub reference: String,
    pub digest: String,
    pub config: OwnedHandle<Bytes>,
}

impl crate::ImageMetaResolver {
    pub fn from_raw(raw: u64) -> Self {
        Self(Handle(raw))
    }
    pub fn raw(&self) -> u64 {
        (self.0).0
    }

    pub fn new(meta_resolver: &crate::MetaResolver) -> Result<OwnedHandle<Self>> {
        OwnedHandle::from_raw(unsafe {
            imageresolver::llb_sourceresolver_NewImageMetaResolver(meta_resolver.raw())
        })
    }

    pub fn resolve_image_config(
        &self,
        ctx: Context,
        reference: &str,
        opt: Opt,
    ) -> Result<ImageConfig> {
        let reference = CString::new(reference)
            .map_err(|_| AbiError::new("image reference contains an embedded NUL"))?;
        let mut digest = ptr::null_mut();
        let mut config = 0;
        let mut error = 0;
        let result = unsafe {
            imageresolver::llb_sourceresolver_ImageMetaResolver_ResolveImageConfig(
                self.raw(),
                ctx.raw(),
                reference.as_ptr().cast_mut(),
                opt.raw(),
                &mut digest,
                &mut config,
                &mut error,
            )
        };
        if error != 0 {
            if !digest.is_null() {
                unsafe { llb_sourceresolver_string_free(digest) }
            }
            if config != 0 {
                unsafe { llb_sourceresolver_handle_free(config) }
            }
            return Err(abi_error(error));
        }
        let reference = take_c_string(result)?;
        let digest = take_c_string(digest)?;
        let config = OwnedHandle::from_raw(config)?;
        Ok(ImageConfig {
            reference,
            digest,
            config,
        })
    }
}

impl OwnedHandle<crate::ImageMetaResolver> {
    pub fn resolve_image_config(
        &self,
        ctx: Context,
        reference: &str,
        opt: Opt,
    ) -> Result<ImageConfig> {
        crate::ImageMetaResolver(self.as_handle()).resolve_image_config(ctx, reference, opt)
    }
}

/// Return a mutable C string for APIs which consume a Go-owned string.
pub fn c_string(value: &str) -> Result<CString> {
    CString::new(value).map_err(|_| AbiError::new("string contains an embedded NUL"))
}

/// Expose the raw pointer/length pair used by byte-oriented ABI functions.
pub fn bytes_arg(value: &[u8]) -> (*const c_void, i64) {
    (value.as_ptr().cast(), value.len() as i64)
}

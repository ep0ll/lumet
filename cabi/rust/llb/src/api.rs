//! Safe handwritten Rust façade over the generated C ABI declarations.

use crate::support::{bytes, handles, result_handle};
use crate::{AbiError, Handle, Result};
use prost::Message;
use solver::proto::pb;
use std::ffi::{c_char, c_void, CStr};

unsafe extern "C" {
    pub fn llb_NewDefinitionOp_FromBytes(
        data: *const c_void,
        data_len: i64,
        out_err: *mut u64,
    ) -> u64;
    pub fn llb_error_string(error: u64) -> *mut c_char;
    pub fn llb_string_free(value: *mut c_char);
    pub fn llb_handle_free(handle: u64);
    pub fn llb_context_background() -> u64;
    pub fn llb_context_todo() -> u64;
}
pub(crate) unsafe fn abi_error_string(h: u64) -> *mut c_char {
    llb_error_string(h)
}
pub(crate) unsafe fn abi_string_free(p: *mut c_char) {
    llb_string_free(p)
}
pub(crate) unsafe fn abi_handle_free(h: u64) {
    llb_handle_free(h)
}

pub trait TypedHandle: Copy {
    fn raw(self) -> u64;
    fn from_raw(raw: u64) -> Self;
    fn is_null(self) -> bool {
        self.raw() == 0
    }
}
macro_rules! typed_handles { ($($name:ident),+ $(,)?) => { $(
    impl TypedHandle for crate::$name { fn raw(self) -> u64 { self.0.0 } fn from_raw(raw: u64) -> Self { Self(Handle(raw)) } }
    impl crate::$name { pub fn raw(self) -> u64 { self.0.0 } pub fn from_raw(raw: u64) -> Self { Self(Handle(raw)) } pub fn is_null(self) -> bool { self.raw() == 0 } }
)+ }; }
typed_handles!(
    DefinitionOp,
    DiffOp,
    ExecOp,
    ExecState,
    FileOp,
    MergeOp,
    PassthroughOp,
    SourceOp,
    State,
    Vertex,
    Output,
    Definition,
    SourceMap,
    MarshalCacheInstance,
    MarshalCache,
    OpMetadata,
    EnvList,
    ConstraintsOpt,
    CDIDeviceOption,
    RunOption,
    SSHOption,
    SecretOption,
    StateOption,
    TmpfsOption,
    AuthOption,
    FileInfoOption,
    GitBundleOption,
    GitOption,
    HTTPOption,
    ImageBlobOption,
    ImageOption,
    LocalOption,
    OCILayoutOption,
    ResolveMode,
    ChmodOpt,
    ChownOpt,
    ChownOption,
    CopyInfo,
    CopyOption,
    CreatedTime,
    FileAction,
    MkdirInfo,
    MkdirOption,
    MkfileInfo,
    MkfileOption,
    RmInfo,
    RmOption,
    SymlinkInfo,
    SymlinkOption
);

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Context(pub Handle);
impl Context {
    pub fn background() -> Result<Self> {
        unsafe { result_handle(llb_context_background(), 0, "context.Background").map(Self) }
    }
    pub fn todo() -> Result<Self> {
        unsafe { result_handle(llb_context_todo(), 0, "context.TODO").map(Self) }
    }
    pub fn raw(self) -> u64 {
        self.0 .0
    }
}

impl crate::DefinitionOp {
    pub fn from_pb(definition: &pb::Definition) -> Result<Self> {
        let encoded = definition.encode_to_vec();
        let (ptr, len) = bytes(&encoded);
        let mut error = 0;
        let raw = unsafe { llb_NewDefinitionOp_FromBytes(ptr, len, &mut error) };
        result_handle(raw, error, "DefinitionOp::from_pb").map(|h| Self::from_raw(h.0))
    }
    pub fn new(definition: &pb::Definition) -> Result<Self> {
        Self::from_pb(definition)
    }
}

/// Common interface implemented by every exported BuildKit operation handle.
pub trait OutputOp {
    fn output(self) -> crate::Output;
    /// The ABI stores `[]llb.Output` as an opaque runtime value.  It can be
    /// passed back to another ABI call, but cannot be decoded without a Go
    /// slice accessor, so it remains a typed handle here.
    fn inputs(self) -> Handle;
    fn validate(self, context: Context, constraints: crate::ConstraintsOpt) -> Result<()>;
    fn marshal(self, context: Context, constraints: crate::ConstraintsOpt)
        -> Result<MarshalResult>;
}
#[derive(Debug)]
pub struct MarshalResult {
    pub digest: String,
    pub data: Handle,
    pub metadata: crate::OpMetadata,
    pub source_map: crate::SourceMap,
}

fn marshal_result(ptr: *mut c_char, a: u64, b: u64, c: u64, error: u64) -> Result<MarshalResult> {
    if error != 0 {
        return Err(crate::support::error_from_handle(error));
    }
    if ptr.is_null() {
        return Err(AbiError::new("marshal returned a null digest"));
    }
    let digest = unsafe {
        let s = CStr::from_ptr(ptr).to_string_lossy().into_owned();
        llb_string_free(ptr);
        s
    };
    Ok(MarshalResult {
        digest,
        data: Handle(a),
        metadata: crate::OpMetadata::from_raw(b),
        source_map: crate::SourceMap::from_raw(c),
    })
}
macro_rules! op_impl {
    ($ty:ident, $inputs:path, $output:path, $validate:path, $marshal:path) => {
        impl OutputOp for crate::$ty {
            fn output(self) -> crate::Output {
                crate::Output::from_raw(unsafe { $output(self.raw()) })
            }
            fn inputs(self) -> Handle {
                Handle(unsafe { $inputs(self.raw()) })
            }
            fn validate(self, context: Context, constraints: crate::ConstraintsOpt) -> Result<()> {
                let mut e = 0;
                let _ = unsafe { $validate(self.raw(), context.raw(), constraints.raw(), &mut e) };
                if e == 0 {
                    Ok(())
                } else {
                    Err(crate::support::error_from_handle(e))
                }
            }
            fn marshal(
                self,
                context: Context,
                constraints: crate::ConstraintsOpt,
            ) -> Result<MarshalResult> {
                let mut a = 0;
                let mut b = 0;
                let mut c = 0;
                let mut e = 0;
                let p = unsafe {
                    $marshal(
                        self.raw(),
                        context.raw(),
                        constraints.raw(),
                        &mut a,
                        &mut b,
                        &mut c,
                        &mut e,
                    )
                };
                marshal_result(p, a, b, c, e)
            }
        }
    };
}
op_impl!(
    DefinitionOp,
    crate::definition::llb_DefinitionOp_Inputs,
    crate::definition::llb_DefinitionOp_Output,
    crate::definition::llb_DefinitionOp_Validate,
    crate::definition::llb_DefinitionOp_Marshal
);
op_impl!(
    DiffOp,
    crate::diff::llb_DiffOp_Inputs,
    crate::diff::llb_DiffOp_Output,
    crate::diff::llb_DiffOp_Validate,
    crate::diff::llb_DiffOp_Marshal
);
op_impl!(
    ExecOp,
    crate::exec::llb_ExecOp_Inputs,
    crate::exec::llb_ExecOp_Output,
    crate::exec::llb_ExecOp_Validate,
    crate::exec::llb_ExecOp_Marshal
);
op_impl!(
    FileOp,
    crate::fileop::llb_FileOp_Inputs,
    crate::fileop::llb_FileOp_Output,
    crate::fileop::llb_FileOp_Validate,
    crate::fileop::llb_FileOp_Marshal
);
op_impl!(
    MergeOp,
    crate::merge::llb_MergeOp_Inputs,
    crate::merge::llb_MergeOp_Output,
    crate::merge::llb_MergeOp_Validate,
    crate::merge::llb_MergeOp_Marshal
);
op_impl!(
    PassthroughOp,
    crate::passthrough::llb_PassthroughOp_Inputs,
    crate::passthrough::llb_PassthroughOp_Output,
    crate::passthrough::llb_PassthroughOp_Validate,
    crate::passthrough::llb_PassthroughOp_Marshal
);
op_impl!(
    SourceOp,
    crate::source::llb_SourceOp_Inputs,
    crate::source::llb_SourceOp_Output,
    crate::source::llb_SourceOp_Validate,
    crate::source::llb_SourceOp_Marshal
);

pub use crate::support::{bytes_args, cstring, AbiString};
pub fn handles_as_raw(values: &[Handle]) -> (*const u64, i64) {
    handles(values)
}
pub fn bytes_as_raw(values: &[u8]) -> (*const c_void, i64) {
    bytes(values)
}
pub fn string_from_raw(ptr: *mut c_char) -> Option<String> {
    unsafe { AbiString::from_raw(ptr, llb_string_free).map(|s| s.to_string_lossy()) }
}

fn one(raw: u64, what: &'static str) -> Result<Handle> {
    result_handle(raw, 0, what)
}

/// Safe wrappers for the high-traffic package constructors.  Less common
/// constructors remain available verbatim in the generated modules and use
/// the same `Handle`/`CString` helpers above.
pub fn scratch() -> Result<crate::State> {
    one(unsafe { crate::source::llb_Scratch() }, "Scratch").map(|h| crate::State::from_raw(h.0))
}
pub fn new_state(output: crate::Output) -> Result<crate::State> {
    one(
        unsafe { crate::state::llb_NewState(output.raw()) },
        "NewState",
    )
    .map(|h| crate::State::from_raw(h.0))
}
pub fn new_constraints(options: &[Handle]) -> Result<crate::ConstraintsOpt> {
    let (p, n) = handles(options);
    one(
        unsafe { crate::state::llb_NewConstraints(p, n) },
        "NewConstraints",
    )
    .map(|h| crate::ConstraintsOpt::from_raw(h.0))
}
pub fn image(reference: &str, options: &[Handle]) -> Result<crate::SourceOp> {
    let s = crate::support::cstring_arg(reference)?;
    let (p, n) = handles(options);
    one(
        unsafe { crate::source::llb_Image(s.as_ptr().cast_mut(), p, n) },
        "Image",
    )
    .map(|h| crate::SourceOp::from_raw(h.0))
}
pub fn local(name: &str, options: &[Handle]) -> Result<crate::SourceOp> {
    let s = crate::support::cstring_arg(name)?;
    let (p, n) = handles(options);
    one(
        unsafe { crate::source::llb_Local(s.as_ptr().cast_mut(), p, n) },
        "Local",
    )
    .map(|h| crate::SourceOp::from_raw(h.0))
}
pub fn http(url: &str, options: &[Handle]) -> Result<crate::SourceOp> {
    let s = crate::support::cstring_arg(url)?;
    let (p, n) = handles(options);
    one(
        unsafe { crate::source::llb_HTTP(s.as_ptr().cast_mut(), p, n) },
        "HTTP",
    )
    .map(|h| crate::SourceOp::from_raw(h.0))
}
pub fn git(url: &str, fragment: &str, options: &[Handle]) -> Result<crate::SourceOp> {
    let u = crate::support::cstring_arg(url)?;
    let f = crate::support::cstring_arg(fragment)?;
    let (p, n) = handles(options);
    one(
        unsafe { crate::source::llb_Git(u.as_ptr().cast_mut(), f.as_ptr().cast_mut(), p, n) },
        "Git",
    )
    .map(|h| crate::SourceOp::from_raw(h.0))
}
pub fn new_exec_op(
    base: crate::State,
    proxy_env: Handle,
    read_only: bool,
    constraints: Handle,
) -> Result<crate::ExecOp> {
    one(
        unsafe {
            crate::exec::llb_NewExecOp(base.raw(), proxy_env.raw(), read_only, constraints.raw())
        },
        "NewExecOp",
    )
    .map(|h| crate::ExecOp::from_raw(h.0))
}
pub fn new_diff(
    lower: crate::State,
    upper: crate::State,
    constraints: Handle,
) -> Result<crate::DiffOp> {
    one(
        unsafe { crate::diff::llb_NewDiff(lower.raw(), upper.raw(), constraints.raw()) },
        "NewDiff",
    )
    .map(|h| crate::DiffOp::from_raw(h.0))
}
pub fn merge(inputs: Handle, options: &[Handle]) -> Result<crate::MergeOp> {
    let (p, n) = handles(options);
    one(
        unsafe { crate::merge::llb_Merge(inputs.raw(), p, n) },
        "Merge",
    )
    .map(|h| crate::MergeOp::from_raw(h.0))
}

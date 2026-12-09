//! marshal.go: `Definition` and marshal caching.
use prost::Message;
use solver::proto::pb;
use sys::marshal as m;

use crate::r#async::blocking;
use crate::support::*;

handle_types!(Definition, MarshalCache, MarshalCacheInstance);

/// Result of `Vertex.Marshal`: digest plus opaque handles for data / metadata / source locations.
#[derive(Debug, Clone)]
pub struct MarshalResult { pub digest: String, pub data: u64, pub metadata: u64, pub sources: u64 }

impl Definition {
    /// Decode into the prost `pb::Definition` (needs `llb_Definition_Bytes` on the Go side).
    pub async fn to_pb(&self) -> Result<pb::Definition> {
        let d = self.clone();
        blocking(move || unsafe {
            let (mut len, mut err) = (0i64, 0u64);
            let p = sys::interop::llb_Definition_Bytes(d.id(), &mut len, &mut err);
            check(err)?;
            if p.is_null() { return Err(Error("null definition bytes".into())); }
            let bytes = std::slice::from_raw_parts(p as *const u8, len as usize).to_vec();
            ffi::llb_string_free(p as *mut std::ffi::c_char);
            Ok(pb::Definition::decode(bytes.as_slice())?)
        }).await
    }
    /// Digest of the head op.
    pub fn head(&self) -> Result<String> {
        let mut err = 0;
        let p = unsafe { m::llb_Definition_Head(self.id(), &mut err) };
        check(err)?;
        unsafe { take_string(p) }.ok_or_else(|| Error("null digest".into()))
    }
}

impl MarshalCache {
    pub fn acquire(&self) -> Result<MarshalCacheInstance> {
        MarshalCacheInstance::wrap(unsafe { m::llb_MarshalCache_Acquire(self.id()) })
    }
}
impl MarshalCacheInstance {
    pub fn release(&self) { unsafe { m::llb_MarshalCacheInstance_Release(self.id()) }; }
}

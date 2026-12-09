//! marshal.go: `Definition` and marshal caching.
use prost::Message;
use solver::proto::pb;
use std::collections::BTreeMap;
use sys::marshal as m;

use crate::r#async::blocking;
use crate::support::*;

handle_types!(Definition, MarshalCache, MarshalCacheInstance);

#[derive(Message)]
struct CanonicalDefinition {
    #[prost(bytes = "vec", repeated, tag = "1")]
    def: Vec<Vec<u8>>,
    #[prost(btree_map = "string, message", tag = "2")]
    metadata: BTreeMap<String, pb::OpMetadata>,
    #[prost(message, optional, tag = "3")]
    source: Option<pb::Source>,
}

/// Encode a protobuf Definition with deterministic map ordering matching Go's
/// deterministic protobuf encoder. `prost` uses HashMap for generated map
/// fields, so encoding the same message directly can otherwise vary by order.
pub fn encode_definition(definition: &pb::Definition) -> Vec<u8> {
    CanonicalDefinition {
        def: definition.def.clone(),
        metadata: definition
            .metadata
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect(),
        source: definition.source.clone(),
    }
    .encode_to_vec()
}

/// Result of `Vertex.Marshal`: digest plus opaque handles for data / metadata / source locations.
#[derive(Debug, Clone)]
pub struct MarshalResult {
    pub digest: String,
    pub data: u64,
    pub metadata: u64,
    pub sources: u64,
}

impl Definition {
    /// Return the exact protobuf bytes produced by BuildKit's Go `Definition.Marshal`.
    ///
    /// Keeping this as a byte-oriented ABI operation is important: Go's vtprotobuf
    /// encoder writes map entries in its own iteration order. Decoding into a Rust
    /// `HashMap` and re-encoding cannot preserve those bytes.
    pub async fn to_bytes(&self) -> Result<Vec<u8>> {
        let d = self.clone();
        blocking(move || unsafe {
            let (mut len, mut err) = (0i64, 0u64);
            let p = sys::interop::llb_Definition_Bytes(d.id(), &mut len, &mut err);
            check(err)?;
            if p.is_null() {
                return Err(Error("null definition bytes".into()));
            }
            let bytes = std::slice::from_raw_parts(p as *const u8, len as usize).to_vec();
            ffi::llb_string_free(p as *mut std::ffi::c_char);
            Ok(bytes)
        })
        .await
    }

    /// Decode into the prost `pb::Definition` (needs `llb_Definition_Bytes` on the Go side).
    pub async fn to_pb(&self) -> Result<pb::Definition> {
        Ok(pb::Definition::decode(self.to_bytes().await?.as_slice())?)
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
    pub fn release(&self) {
        unsafe { m::llb_MarshalCacheInstance_Release(self.id()) };
    }
}

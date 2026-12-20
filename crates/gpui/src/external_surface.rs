//! Backend-neutral external surface contract for zero-copy GPU composition.
//!
//! Keeps `gpui` free of `wgpu` and OS-specific graphics crates while giving
//! desktop (DXGI shared `HANDLE` / Metal), Android (`AHardwareBuffer`), and
//! Web (DOM `<canvas>` overlay) a single opaque primitive in `gpui`.

use std::any::Any;
use std::sync::Arc;

use crate::{Bounds, ContentMask, Pixels};

/// Opaque handle to a platform-specific GPU texture/buffer.
pub struct PlatformSurfaceHandle {
    inner: Arc<dyn Any + Send + Sync>,
    pub generation: u64,
}

impl PlatformSurfaceHandle {
    pub fn new<T: Send + Sync + 'static>(handle: T, generation: u64) -> Self {
        Self {
            inner: Arc::new(handle),
            generation,
        }
    }

    pub fn downcast_ref<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.inner.downcast_ref::<T>()
    }
}

/// Primitive describing an externally rendered GPU texture placed in GPUI's scene.
pub struct ExternalSurfacePrimitive {
    pub order: u32,
    pub bounds: Bounds<Pixels>,
    pub content_mask: ContentMask<Pixels>,
    pub surface: PlatformSurfaceHandle,
}

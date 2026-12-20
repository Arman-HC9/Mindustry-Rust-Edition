// port of: Mindustry-160.8/core/src/mindustry/graphics/NvGpuInfo.java

use std::cell::Cell;

use arc_core::core::Core;
use arc_core::graphics::gl_class::Gl;

const GL_GPU_MEM_INFO_TOTAL_AVAILABLE_MEM_NVX: i32 = 0x9048;
const GL_GPU_MEM_INFO_CURRENT_AVAILABLE_MEM_NVX: i32 = 0x9049;

thread_local! {
    static SUPPORTED: Cell<bool> = const { Cell::new(false) };
    static INITIALIZED: Cell<bool> = const { Cell::new(false) };
}

/// Nvidia-specific utility class for querying GPU VRAM information.
/// `NvGpuInfo`
pub struct NvGpuInfo;

impl NvGpuInfo {
    /// `getMaxMemoryKB()`
    pub fn get_max_memory_kb() -> i32 {
        if Self::has_memory_info() { Gl::get_int(GL_GPU_MEM_INFO_TOTAL_AVAILABLE_MEM_NVX) } else { 0 }
    }

    /// `getAvailableMemoryKB()`
    pub fn get_available_memory_kb() -> i32 {
        if Self::has_memory_info() { Gl::get_int(GL_GPU_MEM_INFO_CURRENT_AVAILABLE_MEM_NVX) } else { 0 }
    }

    /// `hasMemoryInfo()`
    pub fn has_memory_info() -> bool {
        if !INITIALIZED.with(|c| c.get()) {
            SUPPORTED.with(|c| c.set(Core::graphics().supports_extension("GL_NVX_gpu_memory_info")));
            INITIALIZED.with(|c| c.set(true));
        }
        SUPPORTED.with(|c| c.get())
    }
}

// SPDX-License-Identifier: Apache-2.0

// Keep the existing binding wrappers next to their headers and native build scripts.
#[cfg(feature = "aom")]
#[path = "aom-sys/src/lib.rs"]
pub(crate) mod aom_sys;
#[cfg(feature = "avm")]
#[path = "avm-sys/src/lib.rs"]
pub(crate) mod avm_sys;
#[cfg(feature = "dav1d")]
#[path = "dav1d-sys/src/lib.rs"]
pub(crate) mod dav1d_sys;
#[cfg(feature = "jpegxl")]
#[path = "libjxl-sys/src/lib.rs"]
pub(crate) mod libjxl_sys;
#[cfg(feature = "png")]
#[path = "libpng-sys/src/lib.rs"]
pub(crate) mod libpng_sys;
#[cfg(feature = "sharpyuv")]
#[path = "libsharpyuv-sys/src/lib.rs"]
pub(crate) mod libsharpyuv_sys;
#[cfg(feature = "libyuv")]
#[path = "libyuv-sys/src/lib.rs"]
pub(crate) mod libyuv_sys;
#[cfg(feature = "android_mediacodec")]
#[path = "ndk-sys/src/lib.rs"]
pub(crate) mod ndk_sys;

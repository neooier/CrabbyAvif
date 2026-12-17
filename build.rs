// Copyright 2024 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

#[cfg(feature = "capi")]
use std::path::PathBuf;

// Compile only enabled backends and resolve each wrapper relative to its
// original directory, including native libraries built from the checkout.
macro_rules! native {
    ($feature:literal, $script:literal) => {
        #[cfg(feature = $feature)]
        {
            #[path = $script]
            mod backend;
            println!("cargo:rerun-if-changed={}", $script);
            let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join($script);
            backend::build(script.parent().unwrap().to_owned())?;
        }
    };
}

fn main() -> Result<(), String> {
    native!("aom", "sys/aom-sys/build.rs");
    native!("avm", "sys/avm-sys/build.rs");
    native!("dav1d", "sys/dav1d-sys/build.rs");
    native!("jpegxl", "sys/libjxl-sys/build.rs");
    native!("png", "sys/libpng-sys/build.rs");
    native!("sharpyuv", "sys/libsharpyuv-sys/build.rs");
    native!("libyuv", "sys/libyuv-sys/build.rs");
    native!("android_mediacodec", "sys/ndk-sys/build.rs");

    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=cbindgen.toml");
    #[cfg(feature = "capi")]
    {
        // Generate the C header.
        let crate_path = env!("CARGO_MANIFEST_DIR");
        let config = cbindgen::Config::from_root_or_default(crate_path);
        let header_file = PathBuf::from(crate_path).join("include/avif/avif.h");
        cbindgen::Builder::new()
            .with_crate(crate_path)
            .with_config(config)
            .generate()
            .unwrap()
            .write_to_file(header_file);
    }
    Ok(())
}

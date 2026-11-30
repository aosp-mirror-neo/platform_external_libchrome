// Copyright 2026 The ChromiumOS Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

//! C++ API of `base/logging/rust_logger`, which `base/logging.cc` uses via
//! `base/logging/rust_logger/rust_logger.h` (generated in `BUILD.gn`).
//! Upstream Chromium generates this API with Crubit (`cpp_api_from_rust`),
//! which ChromeOS doesn't have, so libchrome declares it with `cxx` instead.

use rust_logger::{init_rust_logging, update_rust_log_level};

#[cxx::bridge(namespace = "logging::internal")]
mod ffi {
    extern "Rust" {
        fn init_rust_logging();
        fn update_rust_log_level(min_log_level: i32);
    }
}

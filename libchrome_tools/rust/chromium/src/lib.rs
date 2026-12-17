// Copyright 2026 The ChromiumOS Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

//! Minimal stand-in for Chromium's `chromium` crate
//! (`//build/rust/chromium_prelude`), so that upstream code using
//! `chromium::import!` builds unmodified. Only the imports used by libchrome
//! are supported.

/// Hand-written equivalent of Chromium's bindgen-generated
/// `//base/logging:log_severity_bindgen`. The values must match
/// `base/logging/log_severity.h`.
pub mod log_severity_bindgen {
    pub mod root {
        pub mod logging {
            pub const LOGGING_INFO: i32 = 0;
            pub const LOGGING_WARNING: i32 = 1;
            pub const LOGGING_ERROR: i32 = 2;
            pub const LOGGING_FATAL: i32 = 3;
        }
    }
}

pub use safe_conversions;

#[macro_export]
macro_rules! import {
    () => {};
    ("//base/logging:log_severity_bindgen" as $name:ident; $($rest:tt)*) => {
        use $crate::log_severity_bindgen as $name;
        $crate::import!($($rest)*);
    };
    ("//base:safe_conversions"; $($rest:tt)*) => {
        use $crate::safe_conversions;
        $crate::import!($($rest)*);
    };
}

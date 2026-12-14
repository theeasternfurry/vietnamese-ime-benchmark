use std::ffi::CStr;

use bamboo_core::ffi::{
    BambooEngine,
    bamboo_engine_free,
    bamboo_engine_new,
    bamboo_engine_output,
    bamboo_engine_process_key_buf,
    bamboo_free_string,
};

use crate::Method;

struct EngineHandle(*mut BambooEngine);

impl Drop for EngineHandle {
    fn drop(&mut self) {
        // SAFETY: Pointer được tạo bởi bamboo_engine_new và chỉ giải phóng một lần.
        unsafe {
            bamboo_engine_free(self.0);
        }
    }
}

pub fn transform(input: &str, method: Method) -> String {
    let method_id = match method {
        Method::Telex => 0,
        Method::Vni => 1,
    };

    let engine = bamboo_engine_new(method_id);
    assert!(!engine.is_null(), "Failed to create Bamboo FFI engine");

    let engine = EngineHandle(engine);
    let mut buffer = Vec::<u8>::new();

    for ch in input.chars() {
        loop {
            let mut out_len = 0usize;
            let mut backspaces_chars = 0usize;
            let mut backspaces_bytes = 0usize;

            // SAFETY:
            // - engine là pointer hợp lệ do bamboo_engine_new tạo ra.
            // - buffer có thể ghi tối đa buffer.len() bytes.
            // - Các output pointers là biến riêng biệt, hợp lệ và không overlap.
            // - Khi buffer quá nhỏ, API trả về 1 và không thay đổi engine.
            let status = unsafe {
                bamboo_engine_process_key_buf(
                    engine.0,
                    ch as u32,
                    1,
                    buffer.as_mut_ptr(),
                    buffer.len(),
                    &mut out_len,
                    &mut backspaces_chars,
                    &mut backspaces_bytes,
                )
            };

            if status == 1 {
                assert!(
                    out_len > buffer.len(),
                    "Bamboo FFI returned an invalid buffer capacity"
                );
                buffer.resize(out_len, 0);
                continue;
            }

            assert_eq!(status, 0, "Bamboo FFI failed: {status}");
            break;
        }
    }

    // NONE = 0: lấy output composition hiện tại.
    // SAFETY: engine vẫn còn sống và hợp lệ.
    let output_ptr = unsafe {
        bamboo_engine_output(engine.0, 0)
    };

    assert!(!output_ptr.is_null(), "Bamboo FFI returned null output");

    // Copy output sang String trước khi giải phóng CString.
    // SAFETY: output_ptr được tạo bởi bamboo_engine_output.
    let output = unsafe {
        let output = CStr::from_ptr(output_ptr)
            .to_string_lossy()
            .into_owned();

        bamboo_free_string(output_ptr);
        output
    };

    output
}

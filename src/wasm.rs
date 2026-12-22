use crate::compiler::compile_without_positions;
use std::alloc::{alloc, dealloc, Layout};

fn layout(length: usize) -> Layout {
    Layout::array::<u8>(length.max(1)).expect("the buffer fits in memory")
}

#[no_mangle]
pub extern "C" fn allocate(length: usize) -> *mut u8 {
    unsafe { alloc(layout(length)) }
}

#[allow(clippy::missing_safety_doc)]
#[no_mangle]
pub unsafe extern "C" fn release(pointer: *mut u8, length: usize) {
    dealloc(pointer, layout(length));
}

#[allow(clippy::missing_safety_doc)]
#[no_mangle]
pub unsafe extern "C" fn compile_source(pointer: *const u8, length: usize) -> u64 {
    let source = String::from_utf8_lossy(std::slice::from_raw_parts(pointer, length));
    let result = match compile_without_positions(&source) {
        Ok(compiled) => serde_json::json!({ "code": compiled.code, "diagnostics": [] }),
        Err(diagnostics) => serde_json::json!({ "code": null, "diagnostics": diagnostics }),
    }
    .to_string();
    let output = allocate(result.len());
    std::ptr::copy_nonoverlapping(result.as_ptr(), output, result.len());
    ((output as u64) << 32) | result.len() as u64
}

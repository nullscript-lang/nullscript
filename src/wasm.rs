use crate::compiler::Severity;
use crate::validation::inspect;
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

unsafe fn answer(
    pointer: *const u8,
    length: usize,
    describe: impl FnOnce(&str) -> serde_json::Value,
) -> u64 {
    let source = String::from_utf8_lossy(std::slice::from_raw_parts(pointer, length));
    let result = describe(&source).to_string();
    let output = allocate(result.len());
    std::ptr::copy_nonoverlapping(result.as_ptr(), output, result.len());
    ((output as u64) << 32) | result.len() as u64
}

#[allow(clippy::missing_safety_doc)]
#[no_mangle]
pub unsafe extern "C" fn compile_source(pointer: *const u8, length: usize) -> u64 {
    answer(pointer, length, |source| {
        let (compiled, diagnostics) = inspect(source);
        let has_errors = diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity == Severity::Error);
        let code = (!has_errors).then_some(compiled.code);
        serde_json::json!({ "code": code, "diagnostics": diagnostics })
    })
}

#[allow(clippy::missing_safety_doc)]
#[no_mangle]
pub unsafe extern "C" fn inspect_source(pointer: *const u8, length: usize) -> u64 {
    answer(pointer, length, |source| {
        let (compiled, diagnostics) = inspect(source);
        let mappings: Vec<usize> = compiled
            .segments
            .iter()
            .flat_map(|segment| {
                [
                    segment.generated_line,
                    segment.generated_column,
                    segment.source_line,
                    segment.source_column,
                    segment.source_length,
                ]
            })
            .collect();
        serde_json::json!({
            "code": compiled.code,
            "mappings": mappings,
            "diagnostics": diagnostics,
        })
    })
}

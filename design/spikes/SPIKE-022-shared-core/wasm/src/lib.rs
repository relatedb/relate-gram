//! `merge` over the core as a WASI module, in the manner of gram-frame's binding: the host copies each
//! input into a buffer it allocated here, calls `merge`, and reads the diagnostics (JSON) and the text.

use gram_core::{compose, settings::LoadSettings, Input};
use std::alloc::{alloc, dealloc, Layout};
use std::cell::RefCell;

thread_local! {
    static INPUTS: RefCell<Vec<Vec<u8>>> = const { RefCell::new(Vec::new()) };
    static DIAGNOSTICS: RefCell<String> = const { RefCell::new(String::new()) };
    static TEXT: RefCell<String> = const { RefCell::new(String::new()) };
}

#[no_mangle]
pub extern "C" fn gc_alloc(n: usize) -> *mut u8 {
    unsafe { alloc(Layout::from_size_align(n.max(1), 1).unwrap()) }
}

/// Take the input at `p`, `n` bytes, and free its buffer.
#[no_mangle]
pub extern "C" fn gc_input(p: *mut u8, n: usize) {
    unsafe {
        let bytes = std::slice::from_raw_parts(p, n).to_vec();
        dealloc(p, Layout::from_size_align(n.max(1), 1).unwrap());
        INPUTS.with_borrow_mut(|i| i.push(bytes));
    }
}

/// Merge the inputs given so far. Returns 1 when an error was found.
#[no_mangle]
pub extern "C" fn gc_merge() -> u32 {
    let inputs = INPUTS.with_borrow_mut(std::mem::take);
    let names: Vec<String> = (0..inputs.len()).map(|i| format!("input{}", i + 1)).collect();
    let sources: Vec<compose::Source> = inputs
        .iter()
        .zip(&names)
        .map(|(bytes, name)| compose::Source {
            files: vec![Input { name, bytes }],
            root: None,
        })
        .collect();
    let done = compose::merge(&sources, &LoadSettings::default()).expect("merge");
    let errors = done.diagnostics.iter().any(|d| d.diagnostic.is_error());
    let diagnostics: Vec<serde_json::Value> = done
        .diagnostics
        .iter()
        .map(|d| {
            let x = &d.diagnostic;
            serde_json::json!([d.input, x.code, x.is_error(), x.span.map(|s| [s.line, s.column]), x.message])
        })
        .collect();
    DIAGNOSTICS.set(serde_json::to_string(&diagnostics).unwrap());
    TEXT.set(done.text.unwrap_or_default());
    errors as u32
}

#[no_mangle]
pub extern "C" fn gc_diagnostics() -> *const u8 {
    DIAGNOSTICS.with_borrow(|s| s.as_ptr())
}
#[no_mangle]
pub extern "C" fn gc_diagnostics_len() -> usize {
    DIAGNOSTICS.with_borrow(String::len)
}
#[no_mangle]
pub extern "C" fn gc_text() -> *const u8 {
    TEXT.with_borrow(|s| s.as_ptr())
}
#[no_mangle]
pub extern "C" fn gc_text_len() -> usize {
    TEXT.with_borrow(String::len)
}
/// Release the results.
#[no_mangle]
pub extern "C" fn gc_done() {
    DIAGNOSTICS.set(String::new());
    TEXT.set(String::new());
}

//! C FFI surface for Android JNI / Kotlin bridge.

use crate::adjustments::{apply_adjustment, Adjustment};
use crate::document::Document;
use std::ffi::CStr;
use std::os::raw::c_char;

#[no_mangle]
pub extern "C" fn pstouch_doc_new(width: u32, height: u32) -> *mut Document {
    Box::into_raw(Box::new(Document::new(width, height)))
}

#[no_mangle]
pub unsafe extern "C" fn pstouch_doc_free(doc: *mut Document) {
    if !doc.is_null() {
        drop(Box::from_raw(doc));
    }
}

#[no_mangle]
pub unsafe extern "C" fn pstouch_doc_add_layer(doc: *mut Document, name: *const c_char) -> usize {
    if doc.is_null() {
        return 0;
    }
    let label = if name.is_null() {
        "Layer"
    } else {
        CStr::from_ptr(name).to_str().unwrap_or("Layer")
    };
    (*doc).add_layer(label)
}

#[no_mangle]
pub unsafe extern "C" fn pstouch_doc_composite(doc: *const Document, out_buf: *mut u8, out_len: usize) -> bool {
    if doc.is_null() || out_buf.is_null() {
        return false;
    }
    let composited = (*doc).composite();
    if composited.len() > out_len {
        return false;
    }
    std::ptr::copy_nonoverlapping(composited.as_ptr(), out_buf, composited.len());
    true
}

#[no_mangle]
pub unsafe extern "C" fn pstouch_doc_invert_active(doc: *mut Document) -> bool {
    if doc.is_null() {
        return false;
    }
    let doc_ref = &mut *doc;
    if let Some(layer) = doc_ref.layers.get_mut(doc_ref.active_layer) {
        apply_adjustment(&mut layer.pixels, None, Adjustment::Invert);
        true
    } else {
        false
    }
}

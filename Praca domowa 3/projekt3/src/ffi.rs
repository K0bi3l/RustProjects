use crate::dict::Dict;
use crate::my_string::MyString;

#[no_mangle]
pub extern "C" fn dict_new() -> *mut Dict {
    let dict = Dict::new();
    let ptr = unsafe { libc::malloc(core::mem::size_of::<Dict>()) as *mut Dict };

    if ptr.is_null() {
        return core::ptr::null_mut();
    }

    unsafe {
        core::ptr::write(ptr, dict);
    }
    ptr
}


/// # Safety
/// The `dict` pointer must be a valid pointer containing a `Dict` allocated by `dict_new`.
/// It must not be null (checked internally, but caller should ideally not pass null).
/// After calling this, the pointer is invalid.
#[no_mangle]
pub unsafe extern "C" fn dict_free(dict: *mut Dict) {
    if dict.is_null() {
        return;
    }

    unsafe {
        core::ptr::drop_in_place(dict);
        libc::free(dict as *mut libc::c_void);
    }
}

/// # Safety
/// The `dict` pointer must be valid.
/// The `value` pointer must be a valid null-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn dict_insert(
    dict: *mut Dict,
    key: u64,
    value: *const libc::c_char,
) -> bool {
    if dict.is_null() || value.is_null() {
        return false;
    }

    let c_str = unsafe { core::ffi::CStr::from_ptr(value) };
    let str_slice = match c_str.to_str() {
        Ok(s) => s,
        Err(_) => return false,
    };

    let my_string = match MyString::new_from_str(str_slice) {
        Some(s) => s,
        None => return false,
    };

    unsafe { (*dict).insert(key, my_string) }
}

/// # Safety
/// The `dict` pointer must be valid.
#[no_mangle]
pub unsafe extern "C" fn dict_get(dict: *const Dict, key: u64) -> *const libc::c_char {
    if dict.is_null() {
        return core::ptr::null();
    }

    match unsafe { (*dict).get(key) } {
        Some(s) => s.as_ptr() as *const libc::c_char,
        None => core::ptr::null(),
    }
}


/// # Safety
/// The `dict` pointer must be valid.
#[no_mangle]
pub unsafe extern "C" fn dict_get_len(dict: *const Dict, key: u64) -> usize {
    if dict.is_null() {
        return 0;
    }

    match unsafe { (*dict).get(key) } {
        Some(s) => s.len(),
        None => 0,
    }
}

/// # Safety
/// The `dict` pointer must be valid.
#[no_mangle]
pub unsafe extern "C" fn dict_contains(dict: *const Dict, key: u64) -> bool {
    if dict.is_null() {
        return false;
    }

    unsafe { (*dict).contains(key) }
}

/// # Safety
/// The `dict` pointer must be valid.
#[no_mangle]
pub unsafe extern "C" fn dict_remove(dict: *mut Dict, key: u64) -> bool {
    if dict.is_null() {
        return false;
    }

    unsafe { (*dict).remove(key).is_some() }
}


/// # Safety
/// The `dict` pointer must be valid.
#[no_mangle]
pub unsafe extern "C" fn dict_len(dict: *const Dict) -> usize {
    if dict.is_null() {
        return 0;
    }

    unsafe { (*dict).len() }
}

/// # Safety
/// The `dict` pointer must be valid.
#[no_mangle]
pub unsafe extern "C" fn dict_is_empty(dict: *const Dict) -> bool {
    if dict.is_null() {
        return true;
    }

    unsafe { (*dict).is_empty() }
}

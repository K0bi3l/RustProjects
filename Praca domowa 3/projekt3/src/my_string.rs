use core::slice;
use core::str;

pub struct MyString {
    ptr: *mut u8,
    len: usize,
}

impl MyString {
    pub fn new() -> Self {
        MyString {
            ptr: core::ptr::null_mut(),
            len: 0,
        }
    }
 
    pub fn new_from_str(s: &str) -> Option<Self> {
        if s.is_empty() {
            return Some(Self::new());
        }

        let len = s.len();
        let ptr = unsafe { libc::malloc(len) as *mut u8 };

        if ptr.is_null() {
            return None;
        }

        unsafe {
            core::ptr::copy_nonoverlapping(s.as_ptr(), ptr, len);
        }

        Some(MyString { ptr, len })
    }

    pub fn as_str(&self) -> &str {
        if self.ptr.is_null() || self.len == 0 {
            return "";
        }

        unsafe {
            let bytes = slice::from_raw_parts(self.ptr, self.len);
            str::from_utf8_unchecked(bytes)
        }
    }
 
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn as_ptr(&self) -> *const u8 {
        self.ptr
    }
}

impl Drop for MyString {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe {
                libc::free(self.ptr as *mut libc::c_void);
            }
            self.ptr = core::ptr::null_mut();
            self.len = 0;
        }
    }
}

impl Clone for MyString {
    fn clone(&self) -> Self {
        if self.ptr.is_null() || self.len == 0 {
            return Self::new();
        }

        let ptr = unsafe { libc::malloc(self.len) as *mut u8 };

        if ptr.is_null() {
            return Self::new();
        }

        unsafe {
            core::ptr::copy_nonoverlapping(self.ptr, ptr, self.len);
        }

        MyString {
            ptr,
            len: self.len,
        }
    }
}

impl Default for MyString {
    fn default() -> Self {
        Self::new()
    }
}

impl PartialEq for MyString {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for MyString {}

impl core::fmt::Debug for MyString {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "MyString({:?})", self.as_str())
    }
}

impl core::fmt::Display for MyString {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
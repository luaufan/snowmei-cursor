//! Runtime loading keeps all native libraries out of Cargo's link graph.
use libc::{c_char, c_void, dlclose, dlerror, dlopen, dlsym, RTLD_GLOBAL, RTLD_NOW};
use std::ffi::CStr;
use std::io;
use std::ptr::NonNull;

pub struct Library(NonNull<c_void>);

impl Library {
    pub fn open(soname: &CStr) -> io::Result<Self> {
        // SAFETY: soname is NUL terminated. Every successful handle is owned by Self.
        let ptr = unsafe { dlopen(soname.as_ptr(), RTLD_NOW | RTLD_GLOBAL) };
        NonNull::new(ptr).map(Self).ok_or_else(|| {
            io::Error::other(format!("{}: {}", soname.to_string_lossy(), last_error()))
        })
    }

    pub fn symbol(&self, name: &CStr) -> io::Result<*mut c_void> {
        // SAFETY: handle is live and the name is NUL terminated.
        let ptr = unsafe { dlsym(self.0.as_ptr(), name.as_ptr()) };
        if ptr.is_null() {
            Err(io::Error::other(format!(
                "{}: {}",
                name.to_string_lossy(),
                last_error()
            )))
        } else {
            Ok(ptr)
        }
    }
}

fn last_error() -> String {
    // SAFETY: dlerror returns a thread-local C string valid until the next loader call.
    let ptr: *const c_char = unsafe { dlerror() };
    if ptr.is_null() {
        "no loader diagnostic".into()
    } else {
        unsafe { CStr::from_ptr(ptr) }
            .to_string_lossy()
            .into_owned()
    }
}

impl Drop for Library {
    fn drop(&mut self) {
        unsafe {
            dlclose(self.0.as_ptr());
        }
    }
}

/// Each local declaration names a symbol and gives its exact C ABI.
#[macro_export]
macro_rules! bindings {
    ($vis:vis struct $api:ident($soname:expr) { $(fn $name:ident($($arg:ty),* $(,)?) $(-> $ret:ty)?;)* }) => {
        #[allow(non_snake_case)]
        $vis struct $api {
            $(pub $name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)*
            _library: $crate::ffi::Library,
        }
        impl $api {
            $vis fn load() -> std::io::Result<Self> {
                let library = $crate::ffi::Library::open($soname)?;
                Ok(Self {
                    // SAFETY: declarations match the named library's C signatures;
                    // the library is retained alongside the pointers.
                    $($name: unsafe { std::mem::transmute::<*mut libc::c_void, unsafe extern "C" fn($($arg),*) $(-> $ret)?>(
                        library.symbol(std::ffi::CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()).unwrap())?
                    ) },)*
                    _library: library,
                })
            }
        }
    };
}
pub use crate::bindings;

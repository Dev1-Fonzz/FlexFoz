pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod compiler;
pub mod formatter;
pub mod layout;
#[cfg(not(target_arch = "wasm32"))]
pub mod project;
pub mod lexer;
pub mod vm;

#[cfg(target_arch = "wasm32")]
mod web {
    use std::cell::RefCell;
    thread_local! {
        static INPUT: RefCell<Vec<u8>> = RefCell::new(Vec::new());
        static OUTPUT: RefCell<Vec<u8>> = RefCell::new(Vec::new());
    }

    #[no_mangle]
    pub extern "C" fn ff_input(len: usize) -> *mut u8 {
        INPUT.with(|b| {
            let mut b = b.borrow_mut();
            b.clear();
            b.resize(len.min(1_000_001), 0);
            b.as_mut_ptr()
        })
    }

    #[no_mangle]
    pub extern "C" fn ff_run() -> *const u8 {
        let mut out = Vec::new();
        let result = INPUT.with(|b| {
            let b = b.borrow();
            let src = std::str::from_utf8(&b).map_err(|_| "code is not UTF-8".to_string())?;
            crate::vm::run(&crate::compiler::compile(src)?, &mut out, 5_000_000)
        });
        if let Err(e) = result {
            out.extend_from_slice(format!("Error, {e}\n").as_bytes());
        }
        OUTPUT.with(|o| {
            *o.borrow_mut() = out;
            o.borrow().as_ptr()
        })
    }

    #[no_mangle]
    pub extern "C" fn ff_version() -> *const u8 {
        crate::VERSION.as_ptr()
    }

    #[no_mangle]
    pub extern "C" fn ff_version_len() -> usize {
        crate::VERSION.len()
    }

    #[no_mangle]
    pub extern "C" fn ff_len() -> usize {
        OUTPUT.with(|o| o.borrow().len())
    }
}

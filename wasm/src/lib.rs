//! Opens the core to JavaScript through plain memory. This file is Rust, and
//! is the only part of the generator that Rattle does not compile.

use std::cell::RefCell;
use vitruvian::{catalogue, export, model::Model};

thread_local! {
    static INPUT: RefCell<Vec<u8>> = RefCell::new(Vec::new());
    static OUTPUT: RefCell<String> = RefCell::new(String::new());
    static MODEL: RefCell<Model> = RefCell::new(Model::new());
}

fn give(s: String) -> usize {
    OUTPUT.with(|o| {
        *o.borrow_mut() = s;
        o.borrow().len()
    })
}

#[no_mangle]
pub extern "C" fn input(len: usize) -> *mut u8 {
    INPUT.with(|i| {
        let mut i = i.borrow_mut();
        i.clear();
        i.resize(len, 0);
        i.as_mut_ptr()
    })
}
#[no_mangle]
pub extern "C" fn output() -> *const u8 {
    OUTPUT.with(|o| o.borrow().as_ptr())
}
#[no_mangle]
pub extern "C" fn catalogue_json() -> usize {
    give(export::catalogue_json())
}
/// Builds from the request in `input`, and returns the length of its
/// description, or 0 if the request names no known type.
#[no_mangle]
pub extern "C" fn build() -> usize {
    let text = INPUT.with(|i| String::from_utf8_lossy(&i.borrow()).to_string());
    match catalogue::build(&catalogue::parse(&text)) {
        None => 0,
        Some(m) => {
            let meta = export::meta_json(&m);
            MODEL.with(|x| *x.borrow_mut() = m);
            give(meta)
        }
    }
}
#[no_mangle]
pub extern "C" fn vertices(mat: usize) -> usize {
    MODEL.with(|m| m.borrow().bufs[mat].pos.len() / 3)
}
#[no_mangle]
pub extern "C" fn positions(mat: usize) -> *const f32 {
    MODEL.with(|m| m.borrow().bufs[mat].pos.as_ptr())
}
#[no_mangle]
pub extern "C" fn normals(mat: usize) -> *const i8 {
    MODEL.with(|m| m.borrow().bufs[mat].nrm.as_ptr())
}
/// 0 OBJ, 1 IFC, 2 the plan of a storey, 3 MTL.
#[no_mangle]
pub extern "C" fn export_as(kind: u32, storey: i32) -> usize {
    MODEL.with(|m| {
        let m = m.borrow();
        give(match kind {
            0 => export::obj(&m),
            1 => export::ifc(&m),
            2 => export::plan_svg(&m, storey),
            _ => export::mtl(),
        })
    })
}

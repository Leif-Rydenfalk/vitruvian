//! Opens the core to JavaScript through plain memory. This file is Rust, and
//! is the only part of the generator that Rattle does not compile.

use std::cell::RefCell;
use vitruvian::{catalogue, exchange, export, model::Model};

thread_local! {
    static INPUT: RefCell<Vec<u8>> = RefCell::new(Vec::new());
    static OUTPUT: RefCell<Vec<u8>> = RefCell::new(Vec::new());
    static MODEL: RefCell<Model> = RefCell::new(Model::new());
}

fn give(s: impl Into<Vec<u8>>) -> usize {
    OUTPUT.with(|o| {
        *o.borrow_mut() = s.into();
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
/// Has the inspector walk through the last design, and returns the length of
/// its findings. The facts of the design then carry its verdict.
#[no_mangle]
pub extern "C" fn inspect() -> usize {
    MODEL.with(|m| {
        let mut m = m.borrow_mut();
        catalogue::inspected(&mut m);
        give(export::facts_json(&m))
    })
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
/// The light on each vertex, three bytes each, or nothing where the model
/// leaves the light to the viewer.
#[no_mangle]
pub extern "C" fn lights(mat: usize) -> *const u8 {
    MODEL.with(|m| m.borrow().lit.get(mat).map(|l| l.as_ptr()).unwrap_or(std::ptr::null()))
}
/// 0 OBJ, 1 IFC, 2 the plan of a storey, 3 MTL, 4 DXF, 5 STL, 6 USD, 7 gbXML,
/// 8 CityJSON, 9 rooms, 10 quantities, 11 the report, 12 a day of living.
#[no_mangle]
pub extern "C" fn export_as(kind: u32, storey: i32) -> usize {
    MODEL.with(|m| {
        let m = m.borrow();
        give(match kind {
            0 => export::obj(&m),
            1 => export::ifc(&m),
            2 => export::plan_svg(&m, storey),
            4 => exchange::dxf(&m),
            5 => return give(exchange::stl(&m)),
            6 => exchange::usda(&m),
            7 => exchange::gbxml(&m),
            8 => exchange::cityjson(&m),
            9 => exchange::rooms_csv(&m),
            10 => exchange::bill_csv(&m),
            11 => exchange::report(&m),
            12 => exchange::living_json(&m),
            13 => exchange::structure_csv(&m),
            14 => exchange::services_csv(&m),
            _ => export::mtl(),
        })
    })
}

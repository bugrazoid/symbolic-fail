use std::path::Path;

use libloading::Library;
use object::Object;
use samply_symbols::{debugid::DebugId, DebugIdExt, LibraryInfo, LookupAddress};

use crate::symbol_manager::{SymbolManager, SymbolMap};

mod symbol_manager;

const LIB_NAME: &str = "liblib.so";

#[tokio::main]
async fn main() {
    let exe_path = std::env::current_exe().unwrap();
    std::env::set_current_dir(exe_path.parent().unwrap()).unwrap();

    let lib = unsafe { Library::new(LIB_NAME) }.expect("Load lib");
    let lib_fn: libloading::Symbol<extern "C" fn()> = unsafe { lib.get(b"lib_fn") }.unwrap();
    let lib_fn_ptr = unsafe { lib_fn.clone().try_as_raw_ptr().unwrap() };
    let (lib_addr, lib_name) = get_module_base_address(lib_fn_ptr).unwrap();
    println!("{lib_name}: {lib_addr:x} {:x}", lib_fn_ptr as u64);

    lib_fn();

    let build_id = get_build_id();
    println!("{}", build_id.to_string());

    let library_info = LibraryInfo {
        debug_id: Some(build_id),
        ..Default::default()
    };

    let symbol_manager = SymbolManager::new(Path::new(LIB_NAME));
    let symbol_map = symbol_manager.load_symbol_map(library_info).await;

    let rva = (lib_fn_ptr as usize - lib_addr).try_into().unwrap();
    decode(rva, symbol_map).await;

    println!("=== wholesym ===");

    let config = wholesym::SymbolManagerConfig::new().extra_symbols_directory(".");
    let symbol_manager = wholesym::SymbolManager::with_config(config);

    let symbol_map = symbol_manager
        .load_symbol_map(LIB_NAME, build_id)
        .await
        .unwrap();
    println!("Looking up {rva:x} in {LIB_NAME}. Results:");
    if let Some(address_info) = symbol_map.lookup(LookupAddress::Relative(rva)).await {
        println!(
            "Symbol: {:#x} {}",
            address_info.symbol.address, address_info.symbol.name
        );
        if let Some(frames) = address_info.frames {
            for (i, frame) in frames.into_iter().enumerate() {
                let function = frame.function.unwrap();
                let file = frame.file_path.unwrap().display_path();
                let line = frame.line_number.unwrap();
                println!("  #{i:02} {function} at {file}:{line}");
            }
        }
    } else {
        println!("No symbol for {rva:x} was found.");
    }
}

fn get_module_base_address(addr: *const libc::c_void) -> Option<(usize, &'static str)> {
    unsafe {
        let mut info: libc::Dl_info = std::mem::zeroed();

        if libc::dladdr(addr, &mut info) != 0 {
            use std::{ffi::CStr, path::Path};

            let module_path = Path::new(CStr::from_ptr(info.dli_fname).to_str().unwrap());
            let module_name = module_path
                .file_name()
                .map(|f| f.to_str().unwrap())
                .unwrap();

            Some((info.dli_fbase as usize, module_name))
        } else {
            None
        }
    }
}

async fn decode(rva: u32, symbol_map: SymbolMap) {
    if let Some(symbol) = symbol_map.lookup(LookupAddress::Relative(rva)).await {
        dbg!(&symbol);
        dbg!(symbol.symbol.name.split("\0").collect::<Vec<_>>());
        symbol.frames.iter().for_each(|frame| {
            frame.iter().for_each(|d| {
                println!(
                    "{} [{}:{}]",
                    d.function.as_ref().unwrap_or(&"---".to_string()),
                    d.file_path
                        .as_ref()
                        .map(|f| f.display_path())
                        .unwrap_or("---".to_string()),
                    d.line_number.unwrap_or_default()
                )
            });
        });
    } else {
        panic!();
    }
}

fn get_build_id() -> DebugId {
    let file = std::fs::File::open(LIB_NAME).unwrap();
    let data = object::ReadCache::new(file);
    let obj = object::File::parse(&data).unwrap();

    let build_id = obj.build_id().unwrap().unwrap();
    dbg!(hex::encode(build_id));
    DebugId::from_identifier(build_id, obj.is_little_endian())
}

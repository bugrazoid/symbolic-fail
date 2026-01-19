use std::path::{Path, PathBuf};

use samply_symbols::{
    AddressInfo, CandidatePathInfo, FileAndPathHelper, FileAndPathHelperResult, LibraryInfo,
    LookupAddress, OptionallySendFuture,
};

mod file_content;
mod file_location;

pub struct SymbolManager {
    symbol_manager: samply_symbols::SymbolManager<SymbolManagerHelper>,
}

impl SymbolManager {
    pub fn new(sym_file: &Path) -> Self {
        SymbolManager {
            symbol_manager: samply_symbols::SymbolManager::with_helper(SymbolManagerHelper {
                sym_file: sym_file.into(),
            }),
        }
    }

    pub async fn load_symbol_map(&self, library_info: LibraryInfo) -> SymbolMap {
        SymbolMap {
            symbol_map: self
                .symbol_manager
                .load_symbol_map(&library_info)
                .await
                .unwrap(),
        }
    }
}

struct SymbolManagerHelper {
    sym_file: PathBuf,
}

impl FileAndPathHelper for SymbolManagerHelper {
    type F = file_content::FileContent;
    type FL = file_location::FileLocation;

    fn get_candidate_paths_for_debug_file(
        &self,
        _info: &LibraryInfo,
    ) -> FileAndPathHelperResult<Vec<CandidatePathInfo<Self::FL>>> {
        Ok(vec![CandidatePathInfo::SingleFile(
            file_location::FileLocation {
                path: self.sym_file.clone(),
            },
        )])
    }

    fn get_candidate_paths_for_binary(
        &self,
        _info: &LibraryInfo,
    ) -> FileAndPathHelperResult<Vec<CandidatePathInfo<Self::FL>>> {
        unimplemented!()
    }

    fn get_dyld_shared_cache_paths(
        &self,
        _arch: Option<&str>,
    ) -> FileAndPathHelperResult<Vec<Self::FL>> {
        unimplemented!()
    }

    fn load_file(
        &self,
        location: Self::FL,
    ) -> std::pin::Pin<Box<dyn OptionallySendFuture<Output = FileAndPathHelperResult<Self::F>> + '_>>
    {
        Box::pin(self.load_file_impl(location))
    }
}

impl SymbolManagerHelper {
    async fn load_file_impl(
        &self,
        location: file_location::FileLocation,
    ) -> FileAndPathHelperResult<file_content::FileContent> {
        let file = std::fs::File::open(&location.path)?;
        Ok(file_content::FileContent {
            memmap: unsafe { memmap2::MmapOptions::new().map(&file)? },
        })
    }
}

pub struct SymbolMap {
    symbol_map: samply_symbols::SymbolMap<SymbolManagerHelper>,
}

impl SymbolMap {
    pub async fn lookup(&self, address: LookupAddress) -> Option<AddressInfo> {
        self.symbol_map.lookup(address).await
    }
}

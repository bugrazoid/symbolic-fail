use std::{fmt::Display, path::PathBuf};

#[derive(Debug, Clone)]
pub struct FileLocation {
    pub(super) path: PathBuf,
}

impl samply_symbols::FileLocation for FileLocation {
    fn location_for_dyld_subcache(&self, _suffix: &str) -> Option<Self> {
        unimplemented!()
    }

    fn location_for_external_object_file(&self, _object_file: &str) -> Option<Self> {
        unimplemented!()
    }

    fn location_for_pdb_from_binary(&self, _pdb_path_in_binary: &str) -> Option<Self> {
        unimplemented!()
    }

    fn location_for_source_file(&self, _source_file_path: &str) -> Option<Self> {
        unimplemented!()
    }

    fn location_for_breakpad_symindex(&self) -> Option<Self> {
        unimplemented!()
    }

    fn location_for_dwo(&self, _comp_dir: &str, _path: &str) -> Option<Self> {
        unimplemented!()
    }

    fn location_for_dwp(&self) -> Option<Self> {
        Some(self.clone())
    }
}

impl Display for FileLocation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.path.display())
    }
}

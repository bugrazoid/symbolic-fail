pub(super) struct FileContent {
    pub(super) memmap: memmap2::Mmap,
}

impl samply_symbols::FileContents for FileContent {
    fn len(&self) -> u64 {
        self.memmap.len()
    }

    fn read_bytes_at(
        &self,
        offset: u64,
        size: u64,
    ) -> samply_symbols::FileAndPathHelperResult<&[u8]> {
        Ok(&self.memmap[offset as usize..(offset + size) as usize])
    }

    fn read_bytes_at_until(
        &self,
        range: std::ops::Range<u64>,
        _delimiter: u8,
    ) -> samply_symbols::FileAndPathHelperResult<&[u8]> {
        Ok(&self.memmap[range.start as usize..range.end as usize])
    }

    fn read_bytes_into(
        &self,
        buffer: &mut Vec<u8>,
        offset: u64,
        size: usize,
    ) -> samply_symbols::FileAndPathHelperResult<()> {
        buffer.extend_from_slice(&self.memmap[offset as usize..(offset as usize + size)]);
        Ok(())
    }
}

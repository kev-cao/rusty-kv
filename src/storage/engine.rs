use crate::storage::{memtable::MemTable, sstable::SsTable};

pub trait StorageEngine {
    fn put(&self, key: Vec<u8>, value: Vec<u8>);

    fn get(&self, key: &[u8]) -> Option<&[u8]>;
}

pub struct StorageEngineImpl {
    memtable: MemTable,
    frozen_memtables: Vec<MemTable>,
    sstables: Vec<Vec<SsTable>>,
}

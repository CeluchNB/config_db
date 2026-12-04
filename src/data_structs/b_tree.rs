use crate::data_structs::types::{Key, Value};
use crate::db_constants::{DATA_PATH, DIR_PATH, TABLE_PATH};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read};
use std::marker::PhantomData;

pub struct BTree<K: Key, V: Value> {
    pub root: Page<K, V>,
    pub path: String,
    phantom_key: PhantomData<K>,
    phantom_val: PhantomData<V>,
}

impl<K: Key, V: Value> BTree<K, V> {
    pub fn new(db_name: &str, table_name: &str, key_name: &str) -> Self {
        let file_name = format!("{}.btree", key_name);
        let path_name = format!(
            "{}{}/{}{}/{}/{}",
            DIR_PATH, DATA_PATH, db_name, TABLE_PATH, table_name, file_name
        );
        let file = File::create(&path_name).unwrap();

        file.set_len(536_870_912).unwrap();

        Self {
            root: Page::<K, V>::new(0, path_name.as_str(), PageType::Val),
            path: path_name,
            phantom_key: PhantomData,
            phantom_val: PhantomData,
        }
    }

    pub fn insert(&self, key: K, val: V) -> io::Result<()> {
        Ok(())
    }

    pub fn get_value(&self, key: K) -> Option<V> {
        None
    }
}

enum PageType {
    Val,
    Ref,
}

struct PageItem<K: Key, V: Value> {
    key: K,
    key_len: u32,
    val: V,
    val_len: u32,
}

impl<K: Key, V: Value> PageItem<K, V> {
    pub fn new(key_len: u32, key: K, val_len: u32, val: V) -> Self {
        Self {
            key,
            key_len,
            val,
            val_len,
        }
    }
}

struct Page<K: Key, V: Value> {
    page_type: PageType,
    offset: u32,
    path: String,
    items: Vec<PageItem<K, V>>,
}

impl<K: Key, V: Value> Page<K, V> {
    pub fn new(offset: u32, path: &str, page_type: PageType) -> Self {
        Self {
            page_type: page_type,
            offset: offset,
            path: String::from(path),
            items: Vec::new(),
        }
    }

    pub fn read_block(path: &str, offset: u32) -> io::Result<Self> {
        let file = OpenOptions::new().read(true).open(path)?;
        let mut file = BufReader::new(file);

        let page_type: PageType;
        let mut page_type_buf = [0u8; 1];
        file.read_exact(&mut page_type_buf)?;

        page_type = if page_type_buf[0] == 1 {
            PageType::Val
        } else {
            PageType::Ref
        };

        let mut vec = Vec::new();

        while file.fill_buf()?.is_empty() {
            let mut buf = [0u8; size_of::<usize>()];
            file.read_exact(&mut buf)?;

            let key_len = usize::from_le_bytes(buf);
            let mut key_buf = vec![0u8; key_len];
            file.read_exact(&mut key_buf)?;

            let mut val_len_buf = [0u8; size_of::<usize>()];
            file.read_exact(&mut val_len_buf)?;

            let val_len = usize::from_le_bytes(val_len_buf);
            let mut val_buf = vec![0u8; val_len];
            file.read_exact(&mut val_buf)?;

            vec.push(PageItem::new(
                key_len as u32,
                K::from_utf8(key_buf),
                val_len as u32,
                V::from_utf8(val_buf),
            ));
        }
        Ok(Self {
            offset: offset,
            path: String::from(path),
            page_type: page_type,
            items: vec,
        })
    }

    fn insert(&mut self, key: K, val: V) -> io::Result<()> {
        let mut items = self.items;

        Ok(())
    }

    fn split(&self) -> io::Result<()> {
        Ok(())
    }

    fn get_value(&self) -> Option<V> {
        None
    }

    fn write_block(&self, items: Vec<PageItem<K, V>>) -> io::Result<()> {
        Ok(())
    }
}

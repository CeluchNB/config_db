use crate::data_structs::types::{Key, Value};
use crate::db_constants::{DATA_PATH, DIR_PATH, TABLE_PATH};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Write};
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

        file.set_len(4096).unwrap();

        Self {
            root: Page::<K, V>::new(0, path_name.as_str(), PageType::Val),
            path: path_name,
            phantom_key: PhantomData,
            phantom_val: PhantomData,
        }
    }

    pub fn insert(&self, key: K, val: V) -> io::Result<()> {
        let mut page = Page::<K, V>::read_block(self.path.as_str(), 0)?;
        page.insert(key, val)?;

        Ok(())
    }

    pub fn get_value(&self, key: K) -> Option<V> {
        let page = Page::<K, V>::read_block(self.path.as_str(), 0).unwrap();
        // binary search? Or some math for direct access?
        /* for item in page.items {
            if item.key == key {
                return Some(item.val);
            }
        } */
        page.get_value(key)
    }
}

#[derive(PartialEq, Debug)]
enum PageType {
    Val,
    Ref,
}

struct PageItem<K: Key, V: Value> {
    key: K,
    key_len: usize,
    val: V,
    val_len: usize,
}

impl<K: Key, V: Value> PageItem<K, V> {
    pub fn new(key_len: usize, key: K, val_len: usize, val: V) -> Self {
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

        loop {
            let mut buf = [0u8; size_of::<usize>()];
            file.read_exact(&mut buf)?;
            let is_empty = buf.iter().all(|x| x.clone() == (0 as u8));
            if is_empty {
                break;
            };

            let key_len = usize::from_le_bytes(buf);
            let mut key_buf = vec![0u8; key_len];
            file.read_exact(&mut key_buf)?;

            let mut val_len_buf = [0u8; size_of::<usize>()];
            file.read_exact(&mut val_len_buf)?;

            let val_len = usize::from_le_bytes(val_len_buf);
            let mut val_buf = vec![0u8; val_len];
            file.read_exact(&mut val_buf)?;

            vec.push(PageItem::new(
                key_len,
                K::from_utf8(key_buf),
                val_len,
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
        let mut idx = 0;
        for item in &self.items {
            if item.key > key {
                break;
            }
            idx += 1;
        }

        let key_len = key.len();
        let val_len = val.len();
        self.items
            .insert(idx, PageItem::new(key_len, key, val_len, val));
        self.write_block()?;

        Ok(())
    }

    fn split(&self) -> io::Result<()> {
        Ok(())
    }

    fn get_value(&self, key: K) -> Option<V> {
        let mut idx;
        let mut low_idx = 0;
        let mut high_idx = self.items.len() - 1;
        loop {
            idx = low_idx + (high_idx - low_idx) / 2;
            if self.items[idx].key == key {
                return Some(self.items[idx].val.clone());
            } else if low_idx >= high_idx {
                return None;
            } else if self.items[idx].key < key {
                low_idx = idx + 1;
            } else {
                high_idx = idx - 1;
            }
        }
    }

    fn write_block(&self) -> io::Result<()> {
        let mut file = OpenOptions::new().write(true).open(&self.path)?;

        let type_bit: u8 = if self.page_type == PageType::Ref {
            1
        } else {
            0
        };
        file.write_all(&[type_bit])?;
        for item in &self.items {
            file.write_all(&item.key_len.to_le_bytes())?;
            file.write_all(&item.key.clone().into_bytes())?;
            file.write_all(&item.val_len.to_le_bytes())?;
            file.write_all(&item.val.clone().into_bytes())?;
        }
        file.flush()?;

        Ok(())
    }
}

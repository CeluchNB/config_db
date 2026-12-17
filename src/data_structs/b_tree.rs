use crate::data_structs::types::{Key, Value};
use crate::db_constants::{DATA_PATH, DIR_PATH, TABLE_PATH};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::marker::PhantomData;

const PAGE_SIZE: u16 = 512;
const PAGES: u16 = 21;
const BRANCHING_FACTOR: u16 = 4;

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

        file.set_len((PAGE_SIZE * PAGES) as u64).unwrap();

        Self {
            root: Page::<K, V>::new(0, path_name.as_str(), PageType::Val),
            path: path_name,
            phantom_key: PhantomData,
            phantom_val: PhantomData,
        }
    }

    pub fn insert(&self, key: K, val: V) -> io::Result<()> {
        println!("INSERTING {}", key);
        let mut page = Page::<K, V>::read_block(self.path.as_str(), 0)?;
        // find current val page to insert in
        let mut level = 1;
        loop {
            if page.page_type == PageType::Val || page.items.len() == 0 {
                break;
            }
            let mut idx = 0;
            for item in &page.items {
                if item.key > key {
                    break;
                }
                idx += 1;
            }
            page = Page::<K, V>::read_block(
                self.path.as_str(),
                (((level - 1) * BRANCHING_FACTOR + idx + 1) * PAGE_SIZE) as u32,
            )?;
            level += 1;
        }

        // insert item at correct index
        let mut idx = 0;
        let mut items: Vec<PageItem<K, V>> = page
            .items
            .iter()
            .map(|x| PageItem::new(x.key_len, x.key.clone(), x.val_len, x.val.clone()))
            .collect();

        for item in &items {
            if item.key > key {
                break;
            }
            idx += 1;
        }

        let key_len = key.len();
        let val_len = val.len();
        items.insert(idx, PageItem::new(key_len, key.clone(), val_len, val));

        // split if the page is too big
        let vec_len = items.iter().fold(0, |len, el| {
            len + el.key_len + size_of::<usize>() + el.val_len + size_of::<usize>()
        });

        if vec_len > 400 {
            println!("HITTING LIMIT");
            // split
            let items1 = &items[0..(items.len() / 2)].to_vec();
            let items2 = &items[(items.len() / 2)..].to_vec();
            // TODO: START HERE, THIS ISN'T RIGHT AT ALL
            let parent_offset =
                (page.offset as i32 - 1).abs() / BRANCHING_FACTOR as i32 / PAGE_SIZE as i32;

            println!("PARENT OFFSET {}", parent_offset);
            let mut ref_page = Page::read_block(&self.path, parent_offset as u32)?;
            let mut ref_items: Vec<PageItem<K, String>>;
            let split: [u16; 2];
            if ref_page.page_type == PageType::Val {
                println!("REF PAGE IS VAL");
                split = [PAGE_SIZE, PAGE_SIZE * 2];
                page.clear_block()?;

                ref_items = vec![
                    PageItem::new(
                        items1[0].key_len,
                        items1[0].key.clone(),
                        split[0].to_string().len(),
                        split[0].to_string(),
                    ),
                    PageItem::new(
                        items2[0].key_len,
                        items2[0].key.clone(),
                        split[1].to_string().len(),
                        split[1].to_string(),
                    ),
                ];
            } else {
                println!("ALREADY REF");
                // TODO: HANDLE CHECKING UP A LEVEL
                ref_items = ref_page.items.clone();
                let mut ref_idx = 0;
                loop {
                    println!(
                        "REF IDX {} REF KEY {} KEY {}",
                        ref_idx, ref_items[ref_idx].key, key
                    );
                    if ref_items[ref_idx].key >= key.clone() {
                        break;
                    }
                    ref_idx += 1;
                }
                // TODO: NEED TO HANDLE LEVEL
                split = [
                    PAGE_SIZE * (ref_idx as u16 + 1),
                    PAGE_SIZE * (ref_idx as u16 + 2),
                ];
                ref_items.insert(
                    ref_idx,
                    PageItem::new(
                        items2[0].key_len,
                        items2[0].key.clone(),
                        split[1].to_string().len(),
                        split[1].to_string(),
                    ),
                );
            }
            // must recurse up to find ref page
            /* println!(
                "WRITING REF ITEMS {} {}",
                ref_items[0].key, ref_items[0].val
            );*/
            println!("SPLIT {:?}", split);
            for item in &ref_items {
                println!("REF ITEM {} {}", item.key, item.val);
            }
            ref_page.set_type(PageType::Ref)?;
            ref_page.write_block(&ref_items)?;

            let mut page1: Page<K, V> = Page::new(split[0] as u32, &self.path, PageType::Val);
            let mut page2: Page<K, V> = Page::new(split[1] as u32, &self.path, PageType::Val);
            page1.write_block(items1)?;
            page2.write_block(items2)?;
            // if there are more than 4 refs at root, next layer becomes ref
            // otherwise add ref to current ref page
        } else {
            // write block back
            // find value page
            page.set_type(PageType::Val)?;
            page.write_block(&items)?;
        }

        Ok(())
    }

    pub fn get_value(&self, key: K) -> Option<V> {
        let mut page = Page::<K, V>::read_block(self.path.as_str(), 0).unwrap();
        loop {
            if page.page_type == PageType::Val {
                return page.get_value(key);
            }

            let mut idx = 0;
            loop {
                if page.items[idx].key > key {
                    if idx == 0 {
                        return None;
                    }
                    page = Page::<K, V>::read_block(
                        self.path.as_str(),
                        page.items[idx - 1].val.to_u32(),
                    )
                    .unwrap();
                    break;
                } else if idx == page.items.len() - 1 {
                    // new page at idx
                    page =
                        Page::<K, V>::read_block(self.path.as_str(), page.items[idx].val.to_u32())
                            .unwrap();
                    break;
                }
                idx += 1;
            }
        }
    }
}

#[derive(PartialEq, Debug)]
enum PageType {
    Val,
    Ref,
}

#[derive(Clone)]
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
        file.seek(SeekFrom::Start(offset as u64))?;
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

    pub fn set_type(&mut self, page_type: PageType) -> io::Result<()> {
        self.page_type = page_type;
        Ok(())
    }

    pub fn clear_block(&mut self) -> io::Result<()> {
        let zero = vec![0u8; PAGE_SIZE as usize];
        let mut file = OpenOptions::new().write(true).open(&self.path)?;
        file.seek(SeekFrom::Start(self.offset as u64))?;
        file.write_all(&zero)?;
        Ok(())
    }

    pub fn write_block(&mut self, items: &Vec<PageItem<K, V>>) -> io::Result<()> {
        let mut file = OpenOptions::new().write(true).open(&self.path)?;
        file.seek(SeekFrom::Start(self.offset as u64))?;

        let type_bit: u8 = if self.page_type == PageType::Val {
            1
        } else {
            0
        };
        file.write_all(&[type_bit])?;
        for item in items {
            file.write_all(&item.key_len.to_le_bytes())?;
            file.write_all(&item.key.clone().into_bytes())?;
            file.write_all(&item.val_len.to_le_bytes())?;
            file.write_all(&item.val.clone().into_bytes())?;
        }
        file.flush()?;

        Ok(())
    }
}

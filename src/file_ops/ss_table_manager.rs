use crate::data_structs::{RBTree, SSTable};
use crate::db_constants::{DATA_PATH, DIR_PATH};
use std::collections::HashMap;
use std::fs;
use std::io;

pub struct SSTableManager {
    db_name: String,
    table_name: String,
    key: String,
    tables: HashMap<u8, Vec<SSTable<String, String>>>,
}

impl SSTableManager {
    pub fn new(db_name: &str, table_name: &str, key: &str) -> Self {
        let mut map: HashMap<u8, Vec<SSTable<String, String>>> = HashMap::new();
        map.insert(0, Vec::new());
        return Self {
            db_name: String::from(db_name),
            table_name: String::from(table_name),
            key: String::from(key),
            tables: map,
        };
    }

    // atomic write commercial
    pub fn write(&mut self, tree: &RBTree<String, String>) -> io::Result<()> {
        let mut level: u8 = 0;
        let mut map_count: HashMap<u8, u8> = HashMap::new();

        for (level, count) in &self.tables {
            map_count.insert(level.clone(), count.len() as u8);
        }
        while let Some(table_vec) = self.tables.get_mut(&level) {
            let index = table_vec.len();
            // TODO: START HERE - Getting to the 8th element fails
            if level == 0 {
                // actually insert the tree
                let table = SSTable::new(
                    self.db_name.as_str(),
                    self.table_name.as_str(),
                    self.key.as_str(),
                    level,
                    index as u8,
                    tree,
                )
                .unwrap();

                table_vec.push(table);
            }

            level += 1;
            if table_vec.len() > 1 {
                // merge if more than 2 trees in level
                let table1 = &table_vec[0];
                let table2 = &table_vec[1];

                let level_index: u8 = map_count.get(&level).unwrap_or(&0u8).clone();

                let new_table = table1.merge(table2, level_index)?;
                for ss_table in &mut *table_vec {
                    ss_table.delete()?;
                }
                table_vec.clear();
                // table_vec.shrink_to_fit();

                let mut new_vec = Vec::new();
                new_vec.push(new_table);
                if let Some(old_vec) = self.tables.get_mut(&level) {
                    new_vec.append(old_vec);
                }
                self.tables.insert(level, new_vec);
            }
        }
        Ok(())
    }

    pub fn get_value(&self, key: &str) -> Option<String> {
        let key_bytes = String::from(key).into_bytes();
        for (_level, tables) in &self.tables {
            for table in tables {
                if key_bytes < table.low_key || key_bytes > table.high_key {
                    continue;
                } else {
                    match table.get_value(String::from(key)) {
                        Some(result) => {
                            return Some(result);
                        }
                        None => {
                            continue;
                        }
                    }
                }
            }
        }
        return None;
    }
}

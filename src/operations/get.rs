use super::Base;
use crate::db_constants::{CURRENT_USER_FILE, DATA_PATH, DIR_PATH, REGISTER_FILE};
use crate::in_mem_data::{DATA, DISK_DATA};
use std::fs;
use std::io;

pub struct Get<'a> {
    args: &'a [String],
}

impl<'a> Get<'a> {
    // get table_name key
    pub fn new(args: &'a [String]) -> Self {
        Self { args: args }
    }

    fn current_user(&self) -> std::io::Result<String> {
        let current_user_path = format!("{}{}{}", DIR_PATH, DATA_PATH, CURRENT_USER_FILE);
        let current_user = fs::read_to_string(&current_user_path)?;
        Ok(current_user)
    }

    fn current_db(&self, user: &String) -> std::io::Result<String> {
        let register_path = format!("{}{}{}", DIR_PATH, DATA_PATH, REGISTER_FILE);
        let register_string = fs::read_to_string(&register_path)?;
        for line in register_string.lines() {
            if line.contains(user) {
                let split_line: Vec<&str> = line.split(' ').collect();
                return Ok(String::from(split_line[1]));
            }
        }

        Err(io::Error::new(
            io::ErrorKind::Other,
            "User is not connected to DB",
        ))
    }

    fn search_memory(&self, table_name: &str, index: &str) -> Option<String> {
        return DATA.with(|map_cell| {
            let map = map_cell.borrow_mut();
            let table_key = format!("{}_{}", table_name, index);

            let tree = map.get(&table_key).unwrap();
            let id_arg = &self.args[2];

            let id: String = String::from(id_arg); // .parse().unwrap();
            match tree.find(id) {
                Some(result) => {
                    return Some(result.borrow().val.clone());
                }
                None => {
                    return None;
                }
            }
        });
    }

    fn search_ss_table(&self, table_name: &str, index: &str) -> Option<String> {
        let current_name = self.current_user().unwrap();
        let current_db = self.current_db(&current_name).unwrap();
        return DISK_DATA.with(|map_cell| {
            let map = map_cell.borrow_mut();
            let table_key = format!("{}_{}_{}", current_db, table_name, index);

            if let Some(table_manager) = map.get(&table_key) {
                let id_arg = &self.args[2];

                return table_manager.get_value(id_arg);
            } else {
            }
            return None;
        });
    }
}

impl<'a> Base for Get<'a> {
    const OP_NAME: &'static str = "get";

    fn validate(&self) -> std::io::Result<()> {
        Ok(())
    }

    fn perform(&self) -> std::io::Result<()> {
        let table_name = &self.args[1];
        match self.search_memory(table_name, "id") {
            Some(result) => println!("FOUND {}", result),
            None => match self.search_ss_table(table_name, "id") {
                Some(result) => println!("FOUND {}", result),
                None => println!("NOT FOUND"),
            },
        }
        Ok(())
    }

    fn args(&self) -> &[String] {
        return &(self.args);
    }
}

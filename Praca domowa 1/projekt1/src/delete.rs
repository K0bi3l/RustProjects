use crate::Command;
use crate::error::DbError;
use crate::storage::{Database, Table, DatabaseKey};

pub struct DeleteCommand<'a, K: DatabaseKey> {
    pub table: &'a mut Table<K>,
    pub key: K,
}

impl<'a, K: DatabaseKey> Command for DeleteCommand<'a, K> {
    fn execute(self) -> Result<(), DbError> {
        self.table
            .records
            .remove(&self.key)
            .ok_or(DbError::KeyDoesntExist {
                key: self.key.to_string(),
            })?;
        println!("Record deleted successfully!");
        Ok(())
    }
}

pub fn parse<K: DatabaseKey>(command: &str, db: &mut Database<K>) -> Result<(), DbError> {
    let words: Vec<&str> = command.split_whitespace().collect();
    if words.len() != 4 || words[2].to_lowercase() != "from" {
        return Err(DbError::InvalidCommand {
            command: command.to_owned(),
        });
    }
    let table = db.get_table(words[3])?;
    let key = words[1].parse::<K>().map_err(|_| DbError::InvalidKey {
        key: words[1].into(),
    })?;

    DeleteCommand { table, key }.execute()
}

use crate::Command;
use crate::error::DbError;
use crate::parser::write_queries_to_file;
use crate::storage::{Database,DatabaseKey};

pub struct SaveAsCommand<'a, K: DatabaseKey> {
    pub db: &'a mut Database<K>,
    pub path: String,
}

impl<'a, K: DatabaseKey> Command for SaveAsCommand<'a, K> {
    fn execute(self) -> Result<(), DbError> {
        write_queries_to_file(self.path, self.db.history.queries.as_slice())?;
        println!("Saved successfully!");
        Ok(())
    }
}

pub fn parse<K: DatabaseKey>(command: &str, db: &mut Database<K>) -> Result<(), DbError> {
    if let Some((_, args)) = command.split_once(char::is_whitespace) {
        SaveAsCommand {
            db,
            path: args.trim().trim_matches('"').into(),
        }
        .execute()
    } else {
        Err(DbError::InvalidCommand {
            command: command.to_owned(),
        })
    }
}

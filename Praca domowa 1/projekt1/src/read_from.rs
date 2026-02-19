use crate::Command;
use crate::error::DbError;
use crate::parser::{parse_command, read_queries_from_file};
use crate::storage::{Database, DatabaseKey};


pub struct ReadFromCommand<'a, K: DatabaseKey> {
    pub db: &'a mut Database<K>,
    pub path: String,
}

impl<'a, K: DatabaseKey> Command for ReadFromCommand<'a, K> {
    fn execute(self) -> Result<(), DbError> {
        let queries = read_queries_from_file(self.path.as_str())?;
        for query in queries {
            parse_command(query.as_str(), self.db)?;
        }
        println!("Read from successfully!");
        Ok(())
    }
}

pub fn parse<K: DatabaseKey>(command: &str, db: &mut Database<K>) -> Result<(), DbError> {
    if let Some((_, args)) = command.split_once(char::is_whitespace) {
        ReadFromCommand {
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

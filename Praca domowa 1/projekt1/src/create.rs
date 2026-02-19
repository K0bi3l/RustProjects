use crate::Command;
use crate::error::DbError;
use crate::storage::{Database, Table, DatabaseKey};
use crate::types::{DataType, check_key, match_type};
use std::collections::HashMap;

pub struct CreateCommand<'a, K: DatabaseKey> {
    pub name: String,
    pub key_name: String,
    pub field_types: HashMap<String, DataType>,
    pub db: &'a mut Database<K>,
}

impl<'a, K: DatabaseKey> Command for CreateCommand<'a, K> {
    fn execute(self) -> Result<(), DbError> {
        if self.db.tables.contains_key(&self.name) {
            return Err(DbError::TableAlreadyExists { table: self.name });
        }

        let table = Table::new(self.key_name, self.field_types);
        self.db.tables.insert(self.name, table);
        println!("Table successfully created!");
        Ok(())
    }
}

fn parse_field_def(part: &str, types: &mut HashMap<String, DataType>) -> Result<(), DbError> {
    let part_trimmed = part.trim();
    if part_trimmed.is_empty() {
        return Ok(());
    }

    let (name, type_str) = part_trimmed.split_once(':').ok_or(DbError::InvalidSyntax {
        word: part_trimmed.into(),
        command: "CREATE".into(),
    })?;

    let field_name = name.trim().to_string();
    let field_type_str = type_str.trim();

    if types.contains_key(&field_name) {
        return Err(DbError::InvalidField { field: field_name });
    }

    let field_type_val = match_type(field_type_str)?;
    types.insert(field_name, field_type_val);
    Ok(())
}

fn validate_create_header(header: &str) -> Result<(&str, &str), DbError> {
    let words: Vec<&str> = header.split_whitespace().collect();
    if words.len() < 4 {
        return Err(DbError::InvalidSyntax {
            word: "Too few arguments".into(),
            command: "CREATE".into(),
        });
    }

    let table_name = words[1];
    let key_keyword = words[2];
    let key_name = words[3];

    if key_keyword.to_lowercase() != "key" {
        return Err(DbError::InvalidSyntax {
            word: key_keyword.to_owned(),
            command: "CREATE".into(),
        });
    }
    check_key(key_name)?;

    Ok((table_name, key_name))
}

pub fn parse< K: DatabaseKey>(command: &str, db: &mut Database<K>) -> Result<(), DbError> {
    if let Some((header, fields_part)) = command.split_once("FIELDS") {
        let (table_name, key_name) = validate_create_header(header.trim())?;

        let mut types = HashMap::new();
        for part in fields_part.split(',') {
            parse_field_def(part, &mut types)?;
        }
        let key_type = types.get(key_name).ok_or(DbError::InvalidKey {
            key: key_name.into(),
        })?;

        if *key_type != K::get_kind() {
            return Err(DbError::InvalidKey {
                key: key_name.into(),
            });
        }
        CreateCommand {
            name: table_name.to_string(),
            key_name: key_name.to_string(),
            field_types: types,
            db,
        }
        .execute()
    } else {
        Err(DbError::InvalidSyntax {
            word: "MISSING FIELDS".into(),
            command: "CREATE".into(),
        })
    }
}

use crate::Command;
use crate::error::DbError;
use crate::storage::{Database, Record, Table, DatabaseKey};
use crate::types::{ Value, parse_value};
use std::collections::HashMap;

pub struct InsertCommand<'a, K: DatabaseKey> {
    pub fields: HashMap<String, Value>,
    pub table: &'a mut Table<K>,
}

impl<'a, K: DatabaseKey> InsertCommand<'a, K> {
    fn resolve_primary_key(&self) -> Result<K, DbError> {
        let key_name = &self.table.key_name;
        let key_value_enum = self
            .fields
            .get(key_name)
            .ok_or_else(|| DbError::InvalidKey {
                key: format!("Missing key '{}'", key_name),
            })?
            .clone();
        let primary_key = K::from_value(key_value_enum)?;
        if self.table.records.contains_key(&primary_key) {
            return Err(DbError::InvalidKey {
                key: "Duplicate key".to_string(),
            });
        }
        Ok(primary_key)
    }

    fn validate_field_types(&mut self) -> Result<(), DbError> {
        for (input_name, input_value) in &mut self.fields {
            let expected_type =
                self.table
                    .fields
                    .get(input_name)
                    .ok_or_else(|| DbError::InvalidField {
                        field: input_name.clone(),
                    })?;

            match (expected_type, &*input_value) {
                (exp, val) if val.matches_type(exp) => continue,
                _ => {
                    return Err(DbError::InvalidField {
                        field: format!("Type mismatch '{}'", input_name),
                    });
                }
            }
        }
        Ok(())
    }
}

impl<'a, K: DatabaseKey> Command for InsertCommand<'a, K> {
    fn execute(mut self) -> Result<(), DbError> {
        let primary_key = self.resolve_primary_key()?;
        self.validate_field_types()?;
        let record = Record {
            values: self.fields,
        };
        self.table.records.insert(primary_key, record);
        println!("Record inserted successfully");
        Ok(())
    }
}

pub fn parse<K: DatabaseKey>(command: &str, db: &mut Database<K>) -> Result<(), DbError> {
    let (assignments, table_name) = command.split_once("INTO").ok_or(DbError::InvalidSyntax {
        word: "INTO".into(),
        command: "INSERT".into(),
    })?;
    let table = db.get_table(table_name.trim())?;
    let mut fields = HashMap::new();
    let body = assignments.trim();
    let body = if body.to_lowercase().starts_with("insert") {
        &body[6..]
    } else {
        body
    };
    for part in body.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (key, val_str) = part.split_once('=').ok_or(DbError::InvalidSyntax {
            word: part.into(),
            command: "INSERT".into(),
        })?;
        if fields.contains_key(key.trim()) {
            return Err(DbError::InvalidField {
                field: key.trim().into(),
            });
        }
        fields.insert(key.trim().into(), parse_value(val_str.trim()));
    }
    InsertCommand { fields, table }.execute()
}

use crate::error::DbError;
use crate::types::{DataType, Value};
use std::collections::{BTreeMap, HashMap};
use std::fmt::{self, Debug, Formatter};
use std::str::FromStr;

pub struct Record {
    pub values: HashMap<String, Value>,
}

impl Debug for Record {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let mut builder = f.debug_map();
        for (key, value) in self.values.iter() {
            builder.entry(key, value);
        }
        builder.finish()
    }
}

pub struct Table<K: DatabaseKey> {
    pub key_name: String,
    pub fields: HashMap<String, DataType>,
    pub records: BTreeMap<K, Record>,
}

impl<K: DatabaseKey> Table<K> {
    pub fn new(key_name: String, fields: HashMap<String, DataType>) -> Self {
        Self {
            key_name,
            fields,
            records: BTreeMap::new(),
        }
    }
}

pub struct DbHistory {
    pub queries: Vec<String>,
}
impl DbHistory {
    pub fn new() -> Self {
        Self {
            queries: Vec::new(),
        }
    }
}
impl Default for DbHistory {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Database<K: DatabaseKey> {
    pub history: DbHistory,
    pub tables: HashMap<String, Table<K>>,
}

impl<K: DatabaseKey> Database<K> {
    pub fn new() -> Self {
        Self {
            history: DbHistory::new(),
            tables: HashMap::new(),
        }
    }

    pub fn get_table(&mut self, name: &str) -> Result<&mut Table<K>, DbError> {
        self.tables.get_mut(name).ok_or(DbError::TableNotFound {
            table: name.to_string(),
        })
    }

    pub fn add_to_history(&mut self, command: String) {
        self.history.queries.push(command);
    }
}

impl<K: DatabaseKey> Default for Database<K> {
    fn default() -> Self {
        Self::new()
    }
}

pub enum AnyDatabase {
    StringDatabase(Database<String>),
    IntDatabase(Database<i64>),
}

pub trait DatabaseKey: Ord + Clone + FromStr {
    fn get_kind() -> DataType;
    fn from_value(value: Value) -> Result<Self, DbError>;
    fn to_string(&self) -> String;
}

impl DatabaseKey for String {

    fn get_kind() -> DataType {
        DataType::String
    }
    fn from_value(value: Value) -> Result<Self, DbError> {
        match value {
            Value::String(s) => Ok(s),
            _ => Err(DbError::InvalidKey {
                key: "string".to_string(),
            }),
        }
    }
    fn to_string(&self) -> String {
        ToString::to_string(&self)
    }
}

impl DatabaseKey for i64 {

    fn get_kind() -> DataType {
        DataType::Integer
    }
    fn from_value(value: Value) -> Result<Self, DbError> {
        match value {
            Value::Integer(i) => Ok(i),
            _ => Err(DbError::InvalidKey {
                key: "integer".to_string(),
            }),
        }
    }
    fn to_string(&self) -> String {
        ToString::to_string(&self)
    }
}

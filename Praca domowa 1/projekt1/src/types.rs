use crate::error::DbError;
use clap::ValueEnum;
use std::fmt::{self, Debug, Display, Formatter};

#[derive(ValueEnum, Clone, Debug)]
pub enum KeyType {
    String,
    Int,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DataType {
    Integer,
    Float,
    String,
    Boolean,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Operation {
    Equal,
    NotEqual,
    Smaller,
    SmallerEqual,
    Greater,
    GreaterEqual,
}

#[derive(Clone)]
pub enum Value {
    Boolean(bool),
    Integer(i64),
    Float(f64),
    String(String),
}

impl Value {
    pub fn matches_type(&self, expected_type: &DataType) -> bool {
        matches!(
            (self, expected_type),
            (Value::Boolean(_), DataType::Boolean)
                | (Value::Integer(_), DataType::Integer)
                | (Value::Float(_), DataType::Float)
                | (Value::String(_), DataType::String)
        )
    }
}

impl Display for Value {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Value::Boolean(b) => write!(f, "{}", if *b { "TRUE" } else { "FALSE" }),
            Value::Integer(i) => write!(f, "{}", i),
            Value::Float(float) => write!(f, "{}", float),
            Value::String(s) => write!(f, "{}", s),
        }
    }
}

impl Debug for Value {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(self, f)
    }
}



pub fn match_type(type_name: &str) -> Result<DataType, DbError> {
    let value_type = match type_name.to_lowercase().as_str() {
        "bool" | "boolean" => DataType::Boolean,
        "int" | "integer" | "i64" => DataType::Integer,
        "float" | "double" | "f64" => DataType::Float,
        "string" | "str" | "text" => DataType::String,
        _ => {
            return Err(DbError::UnknownType {
                etype: type_name.to_owned(),
            });
        }
    };
    Ok(value_type)
}

pub fn check_key(key: &str) -> Result<(), DbError> {
    if key.parse::<bool>().is_ok() {
        return Err(DbError::InvalidKey {
            key: key.to_owned(),
        });
    }
    if key.parse::<i64>().is_ok() {
        return Err(DbError::InvalidKey {
            key: key.to_owned(),
        });
    }
    if key.parse::<f64>().is_ok() {
        return Err(DbError::InvalidKey {
            key: key.to_owned(),
        });
    }
    Ok(())
}

pub fn parse_value(input: &str) -> Value {
    if let Ok(b) = input.parse::<bool>() {
        return Value::Boolean(b);
    }
    if let Ok(i) = input.parse::<i64>() {
        return Value::Integer(i);
    }
    if let Ok(f) = input.parse::<f64>() {
        return Value::Float(f);
    }
    Value::String(input.trim_matches('"').trim_matches('\'').to_string())
}

use std::io;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DbError {
    #[error("Invalid field - {field}")]
    InvalidField { field: String },
    #[error("Invalid key - {key}")]
    InvalidKey { key: String },
    #[error("Table {table} not found")]
    TableNotFound { table: String },
    #[error("Table {table} already exists")]
    TableAlreadyExists { table: String },
    #[error("{command} - Invalid command")]
    InvalidCommand { command: String },
    #[error("Incorrect syntax near {word} - {command}")]
    InvalidSyntax { word: String, command: String },
    #[error("Unknown type - {etype}")]
    UnknownType { etype: String },
    #[error("Invalid Type - {etype}")]
    InvalidType { etype: String },
    #[error("Key {key} doesn't exist")]
    KeyDoesntExist { key: String },
    #[error("IO Error")]
    IoError(#[from] io::Error),
}

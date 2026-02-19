pub mod create;
pub mod delete;
pub mod error;
pub mod insert;
pub mod parser;
pub mod read_from;
pub mod save_as;
pub mod select;
pub mod storage;
pub mod types;

pub use error::DbError;
pub use parser::parse_command;
pub use storage::{AnyDatabase,DatabaseKey ,Database, Record, Table};
pub use types::{DataType, KeyType, Value};

pub trait Command {
    fn execute(self) -> Result<(), DbError>;
}

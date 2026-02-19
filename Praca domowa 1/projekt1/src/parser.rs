use crate::create;
use crate::delete;
use crate::error::DbError;
use crate::insert;
use crate::read_from;
use crate::save_as;
use crate::select;
use crate::storage::{Database, DatabaseKey};
use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Write};

pub fn read_queries_from_file(path: &str) -> Result<Vec<String>, DbError> {
    let file = File::open(path)?;
    let mut result = Vec::new();
    let reader = BufReader::new(file);
    for line_res in reader.lines() {
        result.push(line_res?);
    }
    Ok(result)
}

pub fn write_queries_to_file(path: String, queries: &[String]) -> Result<(), DbError> {
    let file = File::create(path)?;
    let mut writer = BufWriter::new(file);
    for query in queries {
        writeln!(writer, "{}", query)?;
    }
    Ok(())
}

pub fn parse_command<K>(command: &str, db: &mut Database<K>) -> Result<(), DbError>
where
    K: DatabaseKey,
{
    let words: Vec<&str> = command.split_whitespace().collect();
    if words.is_empty() {
        return Ok(());
    }

    match words[0].to_lowercase().as_str() {
        "create" => create::parse(command, db),
        "insert" => insert::parse(command, db),
        "delete" => delete::parse(command, db),
        "select" => select::parse(command, db),
        "read_from" => read_from::parse(command, db),
        "save_as" => save_as::parse(command, db),
        _ => Err(DbError::InvalidCommand {
            command: command.to_string(),
        }),
    }
}

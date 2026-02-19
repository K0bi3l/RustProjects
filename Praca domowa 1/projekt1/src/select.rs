use crate::Command;
use crate::error::DbError;
use crate::storage::{Database, Record, Table, DatabaseKey};
use crate::types::{ Operation, Value, parse_value};

pub struct Cond {
    pub field_name: String,
    pub operator: Operation,
    pub value: Value,
}

impl Cond {
    pub fn check(&self, record: &Record) -> bool {
        if let Some(val) = record.values.get(&self.field_name) {
            match (val, &self.value, &self.operator) {
                (Value::Integer(v1), Value::Integer(v2), op) => compare(v1, v2, op),
                (Value::Float(v1), Value::Float(v2), op) => compare(v1, v2, op),
                (Value::String(v1), Value::String(v2), op) => compare(v1, v2, op),
                (Value::Boolean(v1), Value::Boolean(v2), op) => match op {
                    Operation::Equal => v1 == v2,
                    Operation::NotEqual => v1 != v2,
                    _ => false,
                },
                _ => false,
            }
        } else {
            false
        }
    }
}

fn compare<T: PartialOrd>(v1: &T, v2: &T, op: &Operation) -> bool {
    match op {
        Operation::Equal => v1 == v2,
        Operation::NotEqual => v1 != v2,
        Operation::Greater => v1 > v2,
        Operation::Smaller => v1 < v2,
        Operation::GreaterEqual => v1 >= v2,
        Operation::SmallerEqual => v1 <= v2,
    }
}

fn parse_condition(input: &str) -> Result<Cond, DbError> {
    let ops = [
        (">=", Operation::GreaterEqual),
        ("<=", Operation::SmallerEqual),
        ("!=", Operation::NotEqual),
        ("=", Operation::Equal),
        (">", Operation::Greater),
        ("<", Operation::Smaller),
    ];
    for (s, op) in ops {
        if let Some((f, v)) = input.split_once(s) {
            return Ok(Cond {
                field_name: f.trim().into(),
                operator: op,
                value: parse_value(v.trim()),
            });
        }
    }
    Err(DbError::InvalidSyntax {
        word: input.into(),
        command: "WHERE".into(),
    })
}

pub struct SelectCommand<'a, K: DatabaseKey> {
    pub table: &'a mut Table<K>,
    pub condition: Option<Cond>,
    pub fields: Vec<String>,
}

impl<'a, K: DatabaseKey> Command for SelectCommand<'a, K> {
    fn execute(self) -> Result<(), DbError> {
        for record in self.table.records.values() {
            if let Some(condition) = &self.condition
                && !condition.check(record)
            {
                continue;
            }

            for field in &self.fields {
                if let Some(val) = record.values.get(field) {
                    print!("{}: {}, ", field, val);
                } else {
                    print!("{}: NULL, ", field);
                }
            }
            println!();
        }
        Ok(())
    }
}

fn parse_fields(part: &str) -> Result<Vec<String>, DbError> {
    let s = part.trim();
    let body = if s.to_lowercase().starts_with("select") {
        &s[6..]
    } else {
        return Err(DbError::InvalidSyntax {
            word: s.into(),
            command: "SELECT".into(),
        });
    };
    Ok(body
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect())
}

fn parse_table_and_cond(rest: &str) -> Result<(&str, Option<Cond>), DbError> {
    let (table, cond) = match rest.split_once("WHERE") {
        Some((t, c)) => (t.trim(), Some(parse_condition(c.trim())?)),
        None => (rest.trim(), None),
    };
    if table.is_empty() {
        return Err(DbError::InvalidSyntax {
            word: "No Table".into(),
            command: "SELECT".into(),
        });
    }
    Ok((table, cond))
}

pub fn parse<K: DatabaseKey>(command: &str, db: &mut Database<K>) -> Result<(), DbError> {
    let (fields_part, rest) = command.split_once("FROM").ok_or(DbError::InvalidSyntax {
        word: "FROM".into(),
        command: "SELECT".into(),
    })?;

    let fields = parse_fields(fields_part)?;
    let (table_name, cond) = parse_table_and_cond(rest)?;
    let table = db.get_table(table_name)?;

    SelectCommand {
        table,
        fields,
        condition: cond,
    }
    .execute()
}

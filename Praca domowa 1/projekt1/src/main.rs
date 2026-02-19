use clap::Parser;
use std::io::{self, Write};

use projekt1::{AnyDatabase, Database, DatabaseKey, KeyType, parse_command};

#[derive(Parser, Debug)]
struct Args {
    #[arg(short = 'k', long)]
    key_type: KeyType,
}

fn program_loop<K>(db: &mut Database<K>)
where
    K: DatabaseKey,
{
    let mut input = String::new();
    loop {
        input.clear();
        match io::stdout().flush() {
            Ok(_) => (),
            Err(e) => {println!("error flushing to stdout: {}", e)},
        }
        match io::stdin().read_line(&mut input) {
            Ok(0) => break,
            Ok(_) => {
                let command = input.trim();
                if command.is_empty() {
                    continue;
                }
                let result = parse_command(command, db);
                match result {
                    Ok(_) => db.add_to_history(command.to_string()),
                    Err(e) => println!("{}", e),
                }
            }
            Err(error) => {
                println!("{}", error);
            }
        }
    }
}

fn main() {
    let args = Args::parse();

    let mut db = match args.key_type {
        KeyType::String => AnyDatabase::StringDatabase(Database::new()),
        KeyType::Int => AnyDatabase::IntDatabase(Database::new()),
    };

    match &mut db {
        AnyDatabase::StringDatabase(database) => program_loop(database),
        AnyDatabase::IntDatabase(database) => program_loop(database),
    };
}

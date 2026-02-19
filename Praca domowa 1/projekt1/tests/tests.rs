use projekt1::Command;
use projekt1::create::CreateCommand;
use projekt1::delete::DeleteCommand;
use projekt1::insert::InsertCommand;
use projekt1::read_from::ReadFromCommand;
use projekt1::save_as::SaveAsCommand;
use projekt1::select::SelectCommand;
use projekt1::{DataType, Database, Record, Table, Value, parse_command};
use std::collections::HashMap;
use std::fs;

#[test]
fn create_struct_int_key() {
    let mut db: Database<i64> = Database::new();
    let mut field_types = HashMap::new();
    field_types.insert("name".to_string(), DataType::String);

    let cmd = CreateCommand {
        name: "users".to_string(),
        key_name: "id".to_string(),
        field_types,
        db: &mut db,
    };

    assert!(cmd.execute().is_ok());
    assert!(db.tables.contains_key("users"));
    assert_eq!(db.tables["users"].key_name, "id");
}

#[test]
fn insert_struct_string_key() {
    let mut db: Database<String> = Database::new();

    let mut types = HashMap::new();
    types.insert("age".to_string(), DataType::String);
    let table = Table::new("age".to_string(), types);
    db.tables.insert("login".to_string(), table);

    let mut fields = HashMap::new();
    fields.insert("age".to_string(), Value::String("30".to_string()));

    let table_ref = db.tables.get_mut("login").unwrap();

    let cmd = InsertCommand {
        fields,
        table: table_ref,
    };

    assert!(cmd.execute().is_ok());
    assert!(db.tables["login"].records.contains_key("30"));
}

#[test]
fn delete_struct_int_key() {
    let mut db: Database<i64> = Database::new();
    let table = Table::new("id".to_string(), HashMap::new());
    db.tables.insert("items".to_string(), table);

    let record = Record {
        values: HashMap::new(),
    };
    db.tables
        .get_mut("items")
        .unwrap()
        .records
        .insert(100, record);

    let table_ref = db.tables.get_mut("items").unwrap();
    let cmd = DeleteCommand {
        table: table_ref,
        key: 100,
    };

    assert!(cmd.execute().is_ok());
    assert!(db.tables["items"].records.is_empty());
}

#[test]
fn select_struct_no_where() {
    let mut db: Database<String> = Database::new();
    let table = Table::new("code".to_string(), HashMap::new());
    db.tables.insert("products".to_string(), table);

    let table_ref = db.tables.get_mut("products").unwrap();

    let cmd = SelectCommand {
        table: table_ref,
        condition: None,
        fields: vec!["code".to_string()],
    };

    assert!(cmd.execute().is_ok());
}

#[test]
fn save_as_struct() {
    let mut db: Database<i64> = Database::new();
    db.add_to_history("CREATE TABLE test".to_string());

    let path = "test_struct_dump.txt";
    let cmd = SaveAsCommand {
        db: &mut db,
        path: path.to_string(),
    };

    assert!(cmd.execute().is_ok());

    let content = fs::read_to_string(path).unwrap();
    assert!(content.contains("CREATE TABLE test"));

    fs::remove_file(path).unwrap_or(());
}

#[test]
fn read_from_struct() {
    let path = "test_struct_script.txt";
    fs::write(path, "CREATE data KEY k FIELDS k: string").unwrap();

    let mut db: Database<String> = Database::new();

    let cmd = ReadFromCommand {
        db: &mut db,
        path: path.to_string(),
    };

    assert!(cmd.execute().is_ok());
    assert!(db.tables.contains_key("data"));

    fs::remove_file(path).unwrap_or(());
}

#[test]
fn create_parsed_string_key() {
    let mut db: Database<String> = Database::new();
    let cmd = "CREATE students KEY index FIELDS index: string, grade: float";

    assert!(parse_command(cmd, &mut db).is_ok());

    let table = db.tables.get("students").expect("Table should exist");
    assert_eq!(table.fields.get("grade"), Some(&DataType::Float));
}

#[test]
fn insert_parsed_int_key() {
    let mut db: Database<i64> = Database::new();
    let _ = parse_command(
        "CREATE nums KEY val FIELDS val: int, is_even: bool",
        &mut db,
    );
    let cmd = "INSERT val = 10, is_even = true INTO nums";

    assert!(parse_command(cmd, &mut db).is_ok());
    assert!(db.tables["nums"].records.contains_key(&10));
}

#[test]
fn delete_parsed_string_key() {
    let mut db: Database<String> = Database::new();
    let _ = parse_command("CREATE session KEY id FIELDS id: string", &mut db);
    let _ = parse_command("INSERT id = sess_1 INTO session", &mut db);

    assert!(!db.tables["session"].records.is_empty());

    let cmd = "DELETE sess_1 FROM session";
    assert!(parse_command(cmd, &mut db).is_ok());
    assert!(db.tables["session"].records.is_empty());
}

#[test]
fn select_parsed_with_where() {
    let mut db: Database<i64> = Database::new();
    let _ = parse_command("CREATE stats KEY id FIELDS id: int, score: int", &mut db);
    let _ = parse_command("INSERT id=1, score=10 INTO stats", &mut db);
    let _ = parse_command("INSERT id=2, score=99 INTO stats", &mut db);

    let cmd = "SELECT id FROM stats WHERE score > 50";
    assert!(parse_command(cmd, &mut db).is_ok());
}

#[test]
fn save_as_parsed() {
    let mut db: Database<String> = Database::new();
    db.add_to_history("INSERT TEST".to_string());

    let path = "test_parsed_dump.txt";
    let cmd = format!("SAVE_AS \"{}\"", path);

    assert!(parse_command(&cmd, &mut db).is_ok());

    let content = fs::read_to_string(path).unwrap();
    assert!(content.contains("INSERT TEST"));

    fs::remove_file(path).unwrap_or(());
}

#[test]
fn read_from_parsed() {
    let path = "test_parsed_script.txt";
    fs::write(
        path,
        "CREATE loaded KEY id FIELDS id: int\nINSERT id=5 INTO loaded",
    )
    .unwrap();

    let mut db: Database<i64> = Database::new();
    let cmd = format!("READ_FROM \"{}\"", path);

    assert!(parse_command(&cmd, &mut db).is_ok());
    assert!(db.tables.contains_key("loaded"));
    assert!(db.tables["loaded"].records.contains_key(&5));

    fs::remove_file(path).unwrap_or(());
}

use projekt3::{dict, Dict, MyString};

fn main() {
    println!("=== Dictionary Example (AVL Tree) ===\n");

    demo_basic_operations();
    demo_advanced_operations();
    demo_macro_usage();
    demo_performance();

    println!("\n=== Example completed successfully ===");
}

fn demo_basic_operations() {    
    let mut dict = Dict::new();
    println!("Created new empty dictionary");
    println!("Is empty: {}", dict.is_empty());
    println!("Length: {}\n", dict.len());

    println!("--- Inserting elements ---");
    let _ = dict.insert_str(1, "jeden");
    let _ = dict.insert_str(2, "dwa");
    let _ = dict.insert_str(3, "trzy");
    let _ = dict.insert_str(10, "dziesięć");
    let _ = dict.insert_str(5, "pięć");
    println!("Inserted 5 elements");
    println!("Length: {}\n", dict.len());

    if let Some(value) = MyString::new_from_str("sto") {
        dict.insert(100, value);
        println!("Inserted key 100 with MyString");
    }
}

fn demo_advanced_operations() {
    let mut dict = Dict::new();
    let _ = dict.insert_str(1, "jeden");
    let _ = dict.insert_str(10, "dziesięć"); 
    let _ = dict.insert_str(3, "trzy"); 

    println!("\n--- Searching elements ---");
    if let Some(value) = dict.get(1) {
        println!("Key 1: {}", value.as_str());
    }
    match dict.get(999) {
        Some(v) => println!("Key 999: {}", v.as_str()),
        None => println!("Key 999: not found"),
    }

    println!("\n--- Checking key existence ---");
    println!("Contains key 5: {}", dict.contains(5));

    println!("\n--- Removing elements ---");
    if let Some(removed) = dict.remove(3) {
        println!("Removed key 3: {}", removed.as_str());
    }
}

fn demo_macro_usage() {
    println!("\n--- Using dict! macro ---");
    let macro_dict = dict! {
        42 => "answer to everything",
        7 => "lucky number",
        13 => "unlucky number"
    };
    println!("Created dict with macro, length: {}", macro_dict.len());

    for key in [42, 7, 13] {
        if let Some(value) = macro_dict.get(key) {
            println!("  Key {}: {}", key, value.as_str());
        }
    }

    let empty_dict: Dict = dict!();
    println!("\nEmpty dict macro, is_empty: {}", empty_dict.is_empty());
}

fn demo_performance() {
    println!("\n--- Performance test ---");
    let mut large_dict = Dict::new();
    for i in 0..1000 {
        let _ = large_dict.insert_str(i, "value");
    }
    println!("Inserted 1000 elements");
    println!("Length: {}", large_dict.len());
    println!("Contains 500: {}", large_dict.contains(500));
}

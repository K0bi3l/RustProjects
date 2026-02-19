# Struktura Projektu
Projekt zawiera bibliotekę (lib.rs) w skład której wchodzą różne moduły 
oraz część użytkową (main.rs) odpowiadającą za kod konsoli poleceń. 
Projekt zawiera także testy zawarte w pliku tests/tests.rs
### Opis modułów
1. Storage.rs - Definiuje struktury związane z bazą danych.
2. Types.rs - Zawiera definicje typów wspólne dla całego projektu, takie jak Value,DataType
3. Moduły komend - zawierają logikę danego polecenia - implementcję Parse dla konkretnej komendy oraz implemntację Execute dla Command
4. Parser.rs - zawiera funkcję, która przekierowuje do odpowiedniego modułu komendy
5. Error.rs - zawiera definicje błędów stworzone za pomocą biblioteki thiserror

# Funkcjonalności
Program zawiera podstawowe funkcjonalności opisane w punkcie 2 instrukcji do zadania.

# Ulubiony moduł
Dwoma ulubionymi modułami były save_as oraz read_from ze względu na łatwość implementacji operacji I/O w stosunku do języka C.

# Jak uruchomić projekt
Aby uruchomić projekt należy wpisać polecenie ```cargo run -- --key-type type```, gdzie type to string lub int
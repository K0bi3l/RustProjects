/**
 * C Example: Dictionary usage using the Rust FFI interface.
 * 
 * This example demonstrates all available dictionary operations
 * through the C interface.
 * 
 * Compilation (after building the Rust library):
 *   Windows: gcc example.c -L../target/release -lprojekt3 -o example.exe
 *   Linux:   gcc example.c -L../target/release -lprojekt3 -o example
 * 
 * Running:
 *   Windows: Set PATH to include target/release, then run example.exe
 *   Linux:   LD_LIBRARY_PATH=../target/release ./example
 */

#include <stdio.h>
#include <stdint.h>
#include <stdbool.h>
#include <string.h>

/* FFI function declarations */
typedef struct Dict Dict;

extern Dict* dict_new(void);
extern void dict_free(Dict* dict);
extern bool dict_insert(Dict* dict, uint64_t key, const char* value);
extern const char* dict_get(const Dict* dict, uint64_t key);
extern size_t dict_get_len(const Dict* dict, uint64_t key);
extern bool dict_contains(const Dict* dict, uint64_t key);
extern bool dict_remove(Dict* dict, uint64_t key);
extern size_t dict_len(const Dict* dict);
extern bool dict_is_empty(const Dict* dict);

/* Helper to safely print non-null-terminated strings */
void print_value(const Dict* dict, uint64_t key) {
    const char* ptr = dict_get(dict, key);
    size_t len = dict_get_len(dict, key);
    
    if (ptr != NULL && len > 0) {
        printf("Key %llu: ", (unsigned long long)key);
        fwrite(ptr, 1, len, stdout);
        printf("\n");
    } else {
        printf("Key %llu: not found\n", (unsigned long long)key);
    }
}

int main(void) {
    printf("=== Dictionary Example (C Interface) ===\n\n");

    /* 1. Create a new dictionary */
    Dict* dict = dict_new();
    if (dict == NULL) {
        printf("Failed to create dictionary!\n");
        return 1;
    }
    printf("Created new dictionary\n");
    printf("Is empty: %s\n", dict_is_empty(dict) ? "true" : "false");
    printf("Length: %zu\n\n", dict_len(dict));

    /* 2. Insert elements */
    printf("--- Inserting elements ---\n");
    dict_insert(dict, 1, "one");
    dict_insert(dict, 2, "two");
    dict_insert(dict, 3, "three");
    dict_insert(dict, 10, "ten");
    dict_insert(dict, 100, "hundred");
    printf("Inserted 5 elements\n");
    printf("Length: %zu\n\n", dict_len(dict));

    /* 3. Search for elements */
    printf("--- Searching elements ---\n");
    print_value(dict, 1);
    print_value(dict, 10);
    print_value(dict, 100);
    print_value(dict, 999);

    /* 4. Check key existence */
    printf("\n--- Checking key existence ---\n");
    printf("Contains key 3: %s\n", 
           dict_contains(dict, 3) ? "true" : "false");
    printf("Contains key 999: %s\n", 
           dict_contains(dict, 999) ? "true" : "false");

    /* 5. Remove elements */
    printf("\n--- Removing elements ---\n");
    printf("Length before removal: %zu\n", dict_len(dict));
    
    if (dict_remove(dict, 2)) {
        printf("Removed key 2 successfully\n");
    }
    
    printf("Contains key 2 after removal: %s\n", 
           dict_contains(dict, 2) ? "true" : "false");
    printf("Length after removal: %zu\n", dict_len(dict));

    /* 6. Try to remove non-existent key */
    printf("\n--- Removing non-existent key ---\n");
    if (dict_remove(dict, 999)) {
        printf("Removed key 999\n");
    } else {
        printf("Key 999 not found, nothing removed\n");
    }

    /* 7. Insert more elements */
    printf("\n--- Additional insertions ---\n");
    for (uint64_t i = 200; i < 210; i++) {
        dict_insert(dict, i, "bulk");
    }
    printf("Inserted 10 more elements\n");
    printf("Total length: %zu\n", dict_len(dict));

    /* 8. Unicode test */
    printf("\n--- Unicode test ---\n");
    dict_insert(dict, 42, "odpowiedz");
    print_value(dict, 42);

    /* 9. Final state */
    printf("\n--- Final state ---\n");
    printf("Dictionary length: %zu\n", dict_len(dict));
    printf("Is empty: %s\n", dict_is_empty(dict) ? "true" : "false");

    /* 10. Free the dictionary */
    dict_free(dict);
    printf("\nDictionary freed successfully\n");

    printf("\n=== Example completed successfully ===\n");
    return 0;
}

use crate::my_string::MyString;
use crate::avltree::AVLTree;

pub struct Dict {
    tree: AVLTree,
}

impl Dict {
    pub fn new() -> Self {
        Dict { tree: AVLTree::new() }
    }

    pub fn insert(&mut self, key: u64, value: MyString) -> bool {
        self.tree.insert(key, value)
    }
    
    pub fn insert_str(&mut self, key: u64, value: &str) -> bool {
        if let Some(s) = MyString::new_from_str(value) {
            self.tree.insert(key, s)
        } else {
            false
        }
    }

    pub fn get(&self, key: u64) -> Option<&MyString> {
        self.tree.get(key)
    }
    pub fn contains(&self, key: u64) -> bool {
        self.tree.contains(key)
    }

    pub fn remove(&mut self, key: u64) -> Option<MyString> {
        self.tree.remove(key)
    }

    pub fn len(&self) -> usize {
        self.tree.len()
    }
    
    pub fn is_empty(&self) -> bool {
        self.tree.is_empty()
    }
}

impl Default for Dict {
    fn default() -> Self {
        Self::new()
    }
}

use crate::my_string::MyString;

pub struct Node {
    pub key: u64,
    pub value: MyString,
    pub height: i32,
    pub left: *mut Node,
    pub right: *mut Node,
}

impl Node {
    fn new(key: u64, value: MyString) -> *mut Node {
        let ptr = unsafe { libc::malloc(core::mem::size_of::<Node>()) as *mut Node };
        if ptr.is_null() {
            return core::ptr::null_mut();
        }

        unsafe {
            core::ptr::write(
                ptr,
                Node {
                    key,
                    value,
                    height: 1,
                    left: core::ptr::null_mut(),
                    right: core::ptr::null_mut(),
                },
            );
        }
        ptr
    }
    
    unsafe fn free(node: *mut Node) {
        if !node.is_null() {
            core::ptr::drop_in_place(node);
            libc::free(node as *mut libc::c_void);
        }
    }
}

pub struct AVLTree {
    root: *mut Node,
    size: usize,
}

impl AVLTree {
    pub fn new() -> Self {
        AVLTree {
            root: core::ptr::null_mut(),
            size: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.size
    }
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    fn height(&self, node: *mut Node) -> i32 {
        if node.is_null() {
            0
        } else {
            unsafe { (*node).height }
        }
    }

    fn balance_factor(&self, node: *mut Node) -> i32 {
        if node.is_null() {
            0
        } else {
            let left_h = self.height(unsafe { (*node).left });
            let right_h = self.height(unsafe { (*node).right });
            left_h - right_h
        }
    }

    fn update_height(&self, node: *mut Node) {
        if !node.is_null() {
            let left_h = self.height(unsafe { (*node).left });
            let right_h = self.height(unsafe { (*node).right });
            unsafe { (*node).height = 1 + core::cmp::max(left_h, right_h) };
        }
    }

    fn rotate_right(&mut self, y: *mut Node) -> *mut Node {
        let x = unsafe { (*y).left };
        let t2 = unsafe { (*x).right };

        unsafe {
            (*x).right = y;
            (*y).left = t2;
        }

        self.update_height(y);
        self.update_height(x);

        x
    }

    fn rotate_left(&mut self, x: *mut Node) -> *mut Node {
        let y = unsafe { (*x).right };
        let t2 = unsafe { (*y).left };

        unsafe {
            (*y).left = x;
            (*x).right = t2;
        }

        self.update_height(x);
        self.update_height(y);

        y
    }

    fn balance(&mut self, node: *mut Node) -> *mut Node {
        self.update_height(node);
        let bf = self.balance_factor(node);

        if bf > 1 {
            let left = unsafe { (*node).left };
            if self.balance_factor(left) < 0 {
                unsafe { (*node).left = self.rotate_left(left) };
            }
            return self.rotate_right(node);
        }

        if bf < -1 {
            let right = unsafe { (*node).right };
            if self.balance_factor(right) > 0 {
                unsafe { (*node).right = self.rotate_right(right) };
            }
            return self.rotate_left(node);
        }

        node
    }

    pub fn insert(&mut self, key: u64, value: MyString) -> bool {
        if self.contains(key) {
            return false;
        }

        let new_node = Node::new(key, value);
        if new_node.is_null() {
            return false;
        }

        self.root = self.insert_node(self.root, new_node);
        self.size += 1;
        true
    }

    fn insert_node(&mut self, node: *mut Node, new_node: *mut Node) -> *mut Node {
        if node.is_null() {
            return new_node;
        }

        let node_key = unsafe { (*node).key };
        let new_key = unsafe { (*new_node).key };

        if new_key < node_key {
            let left = self.insert_node(unsafe { (*node).left }, new_node);
            unsafe { (*node).left = left };
        } else {
            let right = self.insert_node(unsafe { (*node).right }, new_node);
            unsafe { (*node).right = right };
        }

        self.balance(node)
    }

    pub fn get(&self, key: u64) -> Option<&MyString> {
        let node = self.find_node(key);
        if node.is_null() {
            None
        } else {
            Some(unsafe { &(*node).value })
        }
    }
    
    pub fn contains(&self, key: u64) -> bool {
        !self.find_node(key).is_null()
    }
    
    fn find_node(&self, key: u64) -> *mut Node {
        let mut current = self.root;

        while !current.is_null() {
            let current_key = unsafe { (*current).key };
            if key < current_key {
                current = unsafe { (*current).left };
            } else if key > current_key {
                current = unsafe { (*current).right };
            } else {
                return current;
            }
        }
        core::ptr::null_mut()
    }

    pub fn remove(&mut self, key: u64) -> Option<MyString> {
        if !self.contains(key) {
            return None;
        }

        let mut removed_value: Option<MyString> = None;
        self.root = self.remove_node(self.root, key, &mut removed_value);
        
        if removed_value.is_some() {
            self.size -= 1;
        }
        removed_value
    }

    fn remove_node(
        &mut self,
        node: *mut Node,
        key: u64,
        removed: &mut Option<MyString>,
    ) -> *mut Node {
        if node.is_null() {
            return node;
        }

        let node_key = unsafe { (*node).key };

        if key < node_key {
            let left = self.remove_node(unsafe { (*node).left }, key, removed);
            unsafe { (*node).left = left };
            return self.balance(node);
        }
        
        if key > node_key {
            let right = self.remove_node(unsafe { (*node).right }, key, removed);
            unsafe { (*node).right = right };
            return self.balance(node);
        }
        
        self.handle_node_removal(node, removed)
    }

    fn handle_node_removal(
        &mut self,
        node: *mut Node,
        removed: &mut Option<MyString>,
    ) -> *mut Node {
        let left = unsafe { (*node).left };
        let right = unsafe { (*node).right };
        
        if !left.is_null() && !right.is_null() {
            return self.remove_with_two_children(node, removed);
        }
        
        *removed = Some(unsafe { core::ptr::read(&(*node).value) });
        
        let child = if left.is_null() { right } else { left };
        unsafe { libc::free(node as *mut libc::c_void) };
        child
    }

    fn remove_with_two_children(
        &mut self,
        node: *mut Node,
        removed: &mut Option<MyString>,
    ) -> *mut Node {
        let successor = self.minimum(unsafe { (*node).right });

        unsafe {
            core::mem::swap(&mut (*node).key, &mut (*successor).key);
            core::mem::swap(&mut (*node).value, &mut (*successor).value);
        }

        let succ_key = unsafe { (*successor).key };
        let right = self.remove_node(unsafe { (*node).right }, succ_key, removed);
        unsafe { (*node).right = right };

        self.balance(node)
    }

    fn minimum(&self, mut node: *mut Node) -> *mut Node {
        while !unsafe { (*node).left.is_null() } {
            node = unsafe { (*node).left };
        }
        node
    }

    fn free_subtree(node: *mut Node) {
        if node.is_null() {
            return;
        }

        let left = unsafe { (*node).left };
        let right = unsafe { (*node).right };

        Self::free_subtree(left);
        Self::free_subtree(right);

        unsafe { Node::free(node) };
    }
}

impl Default for AVLTree {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for AVLTree {
    fn drop(&mut self) {
        Self::free_subtree(self.root);
        self.root = core::ptr::null_mut();
    }
}

use std::cell::Cell;
use std::ops::{Deref, DerefMut};

fn main() {
    let greeter = AustroHungarianGreeter::default();
    for i in 1..10 {
        println!("{}",greeter.greet())
    }
}


struct AustroHungarianGreeter {
    counter: Cell<u32>
}

impl AustroHungarianGreeter {
    fn greet(&self) -> &'static str {
        let str = match self.counter.get() % 3 {
            0 =>  "Es lebe der Kaiser!",
            1 => "Möge uns der Kaiser schützen!",
            2 => "Éljen Ferenc József császár!",
            _ => ""
        };
        self.counter.set(self.counter.get() + 1);
        str
    }
}

impl Default for AustroHungarianGreeter {
    fn default() -> Self {
        AustroHungarianGreeter {
            counter: Cell::new(0),
        }
    }
}

impl Drop for AustroHungarianGreeter {
    fn drop(&mut self) {
        println!("Ich habe {} mal gegrüßt", self.counter.get());
    }
}

pub enum HeapOrStack<T> {
    Stack(T),
    Heap(Box<T>),
}




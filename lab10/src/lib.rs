#![allow(dead_code)]

use std::any::Any;
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

pub trait Shape {
    fn area(&self) -> f64;
}

#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub w: f64,
    pub h: f64,
}
#[derive(Debug, Clone, Copy)]
pub struct Circle {
    pub r: f64,
}

impl Shape for Rect {
    fn area(&self) -> f64 {
        self.w * self.h
    }
}
impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.r * self.r
    }
}

/// Funkcja sumuje pola figur.
pub fn total_area_generic<T: Shape>(items: &[T]) -> f64 {
    items.iter().map(|item| item.area()).sum()
}
/// Funkcja sumuje pola figór przekazanych przez slice boxów z dynamicznymi implementorami `Shape`.
pub fn total_area_dyn(items: &[Box<dyn Shape>]) -> f64 {
    items.iter().map(|item| item.area()).sum()
}

pub trait Transform {
    fn name(&self) -> &str;
    fn apply(&self, x: &mut f64);
}

// Transform dodaje `k` do `x`. `name` zwraca "add".
pub struct Add {
    pub k: f64,
}
impl Transform for Add {
    fn name(&self) -> &str {
        "add"
    }
    fn apply(&self, x: &mut f64) {
        *x += self.k;
    }
}

// Transform mnoży `x` przez `k`. `name` zwraca "mul".
pub struct Mul {
    pub k: f64,
}
impl Transform for Mul {
    fn name(&self) -> &str {
        "mul"
    }
    fn apply(&self, x: &mut f64) {
        *x *= self.k;
    }
}

// Funkcja aplikuje `t` do każdego elementu `seq`
pub fn apply_all_dyn(seq: &mut [f64], t: &dyn Transform) {
    for val in seq.iter_mut() {
        t.apply(val);
    }
}

// Funkcja sumuje wszystkie wartości typu i32 w `boxes`
pub fn sum_all_i32(boxes: &[Box<dyn Any>]) -> i32 {
    let mut sum = 0;
    for b in boxes {
        if let Some(&val) = b.downcast_ref::<i32>() {
            sum += val;
        }
    }
    sum
}

// Funkcja uruchamia wątek, sumuje elementy i wypisuje wynik w funkcji głównej.
pub fn spawn_sum(v: Vec<i32>) {
    let handle = thread::spawn(move || {
        v.iter().sum::<i32>()
    });

    let result = handle.join().unwrap();
    println!("Suma: {}", result);
}

// Funkcja uruchamia osobny wątek dla każdego elementu `parts`.
pub fn sum_scoped(parts: &[&[i32]]) -> i32 {
    thread::scope(|s| {
        let mut handles = Vec::new();
        for part in parts {
            handles.push(s.spawn(|| part.iter().sum::<i32>()));
        }

        let mut total = 0;
        for h in handles {
            total += h.join().unwrap();
        }
        total
    })
}
// 7
// Funkcja tworzy muteks z liczbą 0.
// Uruchamia `n_threads` wątków. Każdy z nich wykonuje `iters` iteracji.
// W każdej iteracji mutex jest blokowany i do liczy dodawane jest 1.
// Wątki o indeksach parzystych panikują przy ostatniej iteracji.
// Spowoduje to zatrucie muteksu. Odblokowania go powinny więc odpowiednio obsłużyć zatruty mutex.
// Po uruchomieniu wątków funkcja wykonuje na wszystkich `join`,
// wypisując indeksy wątków, które spanikowały (używając wyniku `join`).
// Na koniec funkcja zwraca wartość zawartą w liczniku w mutexie.
pub fn parallel_increment(n_threads: usize, iters: usize) -> i64 {
    let counter = Arc::new(Mutex::new(0i64));
    let mut handles = Vec::new();

    for i in 0..n_threads {
        let counter_ref = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            for iter in 0..iters {
                if i % 2 == 0 && iter == iters - 1 {
                    panic!("Wątek {} spanikował", i);
                }

                let mut num = counter_ref.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                *num += 1;
            }
        });
        handles.push(handle);
    }

    let mut panicked_indices = Vec::new();

    for (i, h) in handles.into_iter().enumerate() {
        if h.join().is_err() {
            panicked_indices.push(i);
        }
    }

    println!("Panicked threads: {:?}", panicked_indices);

    *counter.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}


// 8
// Funkcja tworzy kanał `mpsc` i `threads` wątków.
// Kanał przyjmuje wiadomości typu `u32`.
// Każdy wątek wysyła do kanału po kolei liczby 1, 2, ..., n.
// Osobny wątek (nie wątek główny!) sumuje wszystkie wartości w kanale.
// Funkcja zwraca sumę obliczoną w tym wątku.
pub fn pipeline(n: i32, n_threads: usize) -> i32 {
    let (tx, rx) = mpsc::channel();

    let aggregator = thread::spawn(move || {
        let mut sum = 0;
        while let Ok(val) = rx.recv() {
            sum += val;
        }
        sum
    });

    let mut producers = Vec::new();
    for _ in 0..n_threads {
        let tx_clone = tx.clone();
        producers.push(thread::spawn(move || {
            for i in 1..=n {
                tx_clone.send(i).unwrap();
            }
        }));
    }

    drop(tx);

    for p in producers {
        p.join().unwrap();
    }

    aggregator.join().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx_eq(a: f64, b: f64, eps: f64) -> bool {
        (a - b).abs() <= eps
    }

    #[test]
    fn test_total_area_generic_rects() {
        let rects = vec![Rect { w: 3.0, h: 4.0 }, Rect { w: 2.5, h: 1.2 }];
        let total = total_area_generic(&rects);
        assert!(approx_eq(total, 15.0, 1e-12));
    }

    #[test]
    fn test_total_area_generic_circles() {
        let circles = vec![Circle { r: 1.0 }, Circle { r: 2.0 }];
        let total = total_area_generic(&circles);
        let expected = std::f64::consts::PI * (1.0 + 4.0);
        assert!(approx_eq(total, expected, 1e-12));
    }

    #[test]
    fn test_total_area_dyn_mixed() {
        let items: Vec<Box<dyn Shape>> = vec![
            Box::new(Rect { w: 3.0, h: 4.0 }),
            Box::new(Circle { r: 1.0 }),
        ];
        let total = total_area_dyn(&items);
        let expected = 12.0 + std::f64::consts::PI * 1.0;
        assert!(approx_eq(total, expected, 1e-12));
    }

    #[test]
    fn test_transform_add_and_apply_all_dyn() {
        let mut seq = [1.0, 2.0, -3.0];
        let add = Add { k: 2.0 };
        apply_all_dyn(&mut seq, &add);
        assert!(approx_eq(seq[0], 3.0, 1e-12));
        assert!(approx_eq(seq[1], 4.0, 1e-12));
        assert!(approx_eq(seq[2], -1.0, 1e-12));
        assert_eq!(add.name(), "add");
    }

    #[test]
    fn test_transform_mul_and_apply_all_dyn() {
        let mut seq = [1.5, -2.0, 0.0];
        let mul = Mul { k: -2.0 };
        apply_all_dyn(&mut seq, &mul);
        assert!(approx_eq(seq[0], -3.0, 1e-12));
        assert!(approx_eq(seq[1], 4.0, 1e-12));
        assert!(approx_eq(seq[2], 0.0, 1e-12));
        assert_eq!(mul.name(), "mul");
    }

    #[test]
    fn test_sum_all_i32_mixed_any() {
        let boxes: Vec<Box<dyn Any>> = vec![
            Box::new(5_i32),
            Box::new(String::from("x")),
            Box::new(7_i32),
            Box::new(3_i64),
        ];
        let s = sum_all_i32(&boxes);
        assert_eq!(s, 12);
    }

    #[test]
    fn test_spawn_sum_large() {
        // We cannot easily assert stdout in unit tests without extra crates; just ensure it completes.
        let v: Vec<i32> = (1..=10_000).collect();
        spawn_sum(v);
    }

    #[test]
    fn test_sum_scoped_parts() {
        let a = [1, 2, 3];
        let b = [10];
        let c = [-5, 0];
        let parts: Vec<&[i32]> = vec![&a, &b, &c];
        let s = sum_scoped(&parts);
        assert_eq!(s, 11);
    }

    #[test]
    fn test_parallel_increment_poison_and_total() {
        // Even-index threads panic at last iteration; they miss exactly one increment.
        let total = parallel_increment(4, 5);
        // Expected increments = n_threads * iters - number_of_even_threads
        // 4 watki * 5 iteracji = 20
        // Watki 0 i 2 panikują przed 5 inkrementacją (robia 4 inkrementacje)
        // Wynik = 5 + 5 + 4 + 4 = 18. (Wzór: 4*5 - 2 = 18)
        let expected = (4 * 5 - 2) as i64;
        assert_eq!(total, expected);
    }

    #[test]
    fn test_pipeline_small() {
        let s = pipeline(3, 2);
        // Kazdy watek (sztuk 2) wysyła 1, 2, 3. Suma = 6.
        // Total = 2 * 6 = 12.
        assert_eq!(s, 12);
    }

    #[test]
    fn test_pipeline_medium() {
        let s = pipeline(10, 3);
        // Kazdy watek (sztuk 3) wysyla 1..10. Suma(1..10) = 55.
        // Total = 3 * 55 = 165.
        assert_eq!(s, 165);
    }
}
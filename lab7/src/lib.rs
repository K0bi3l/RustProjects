use itertools::Itertools;
use std::collections::BTreeSet;

// Nie zmieniaj ciała tej funkcji — jedynie typy.
 pub fn wrap_call<F1, F2>(f1: F1 , f2: F2 ) -> u32 where F1: Fn(u32) -> u32, F2: FnOnce(u32,u32) -> u32
 {
     let f1_rename = f1;
     f2(f1_rename(1), f1_rename(2))
 }

pub fn make_counter(start : i64) -> impl FnMut() -> i64 {
    let mut counter = start;
    move || {
        let res = counter;
        counter += 1;
        res
    }
}

pub fn sum_squares_odd_loop(list: &[u32]) -> u32 {
    let mut sum = 0;
    for number in list {
        if !number.is_multiple_of(2) {
            sum += number * number;
        }
    }
    sum
}

pub fn sum_squares_odd(list: &[u32]) -> u32 {
    list.iter()
        .filter(|&x| !(*x)
            .is_multiple_of(2))
        .map(|&x| x * x)
        .sum()
}

pub fn vertices_loop(edges: &[(u32, u32)]) -> Vec<u32> {
    let mut vertices_set = BTreeSet::new();
    for edge in edges {
        vertices_set.insert(edge.0);
        vertices_set.insert(edge.1);
    }

    let mut vec: Vec<u32> = Vec::new();
    for v in &vertices_set {
        vec.push(*v);
    }


    for i in 0..vec.len() {
        for j in 0..vec.len() {
            if vec[i] <= vec[j] {
                vec.swap(i, j);
            }
        }
    }

    vec.clone()

}

pub fn vertices(edges: &[(u32, u32)]) -> Vec<u32> {
    edges.iter()
        .flat_map(|&(a, b)| vec![a, b])
        .unique()
        .sorted_by(|x,y| x.cmp(y))
        .collect()
}

// Zwraca posortowany rosnąco wektor wierzchołków uczestniczących w jakimkolwiek
// cyklu długości 2 (u->v oraz v->u, u!=v), bez duplikatów.
pub fn cycles_2_loop(edges: &[(u32, u32)]) -> Vec<u32> {
    let mut set = BTreeSet::new();
    for i in 0..edges.len() {
        for j in (i+1)..edges.len() {
            if edges[i].0 == edges[j].1 && edges[i].1 == edges[j].0 && edges[i].0 != edges[i].1 {
                set.insert(edges[i].0);
                set.insert(edges[j].0);
            }
        }
    }

    let mut vec: Vec<u32> = Vec::new();
    for v in &set {
        vec.push(*v);
    }

    for i in 0..vec.len() {
        for j in 0..vec.len() {
            if vec[i] <= vec[j] {
                vec.swap(i, j);
            }
        }
    }

    vec.clone()

}

pub fn cycles_2(edges: &[(u32, u32)]) -> Vec<u32> {
    edges
        .iter()
        .cartesian_product(edges)
        .filter(|(x,y)| x.0 == y.1 && x.1 == y.0 && x.0 != x.1  )
        .flat_map(|(x,y)| [x.0,y.0])
        .unique()
        .collect()
}

pub fn primes_loop(n: u32) -> Vec<u32> {
    let mut primes = Vec::new();
    for i in 2..n {
        let mut prime = true;
        for j in 2..=i/2 {
            if i.is_multiple_of(j) {
                prime = false;
                break;
            }
        }
        if prime {
            primes.push(i)
        }
    }
        primes
}

pub fn primes(n: u32) -> Vec<u32> {
    let mut primes = vec![true;n as usize];
    (2..n)
        .take_while(|x| x * x < n)
        .for_each(|x| {
            (x * x..n)
                .step_by(x as usize)
                .for_each(|y| primes[y as usize] = false)
        });
    (2..n)
        .filter(|&x| primes[x as usize])
        .collect()
}

pub fn run_length_encode_loop(list: &[u32]) -> Vec<(u32, usize)> {
    if list.is_empty() {
        return Vec::new();
    }
    let mut cur_number = list[0];
    let mut cur_number_count = 1;
    let mut cur_index = 1;
    let mut result = Vec::new();
    while cur_index < list.len() {
        while cur_index < list.len() && list[cur_index] == cur_number {
            cur_number_count += 1;
            cur_index += 1;
        }
        if cur_index == list.len() {
            break;
        }
        result.push((cur_number, cur_number_count));
        cur_number = list[cur_index];
        cur_number_count = 1;
        cur_index += 1;
    }
    result.push((cur_number, cur_number_count));
    result
}

pub fn run_length_encode(list: &[u32]) -> Vec<(u32, usize)> {
    if list.is_empty() {
        return Vec::new();
    }
    list
        .iter()
        .chunk_by(|&&x| x)
        .into_iter()
        .map(|(key,chunk)| (key, chunk.count()))
        .collect()
}

pub fn compose_all_loop(fns: &[fn(i32) -> i32]) -> impl Fn(i32) -> i32 {
    move |x| {
        if fns.is_empty() {
            return x;
        }
        let mut res = fns[0](x);
        for fun in fns[1..].iter() {
            res = fun(res);
        }
        res
    }
}

pub fn compose_all(fns: &[fn(i32) -> i32]) -> impl Fn(i32) -> i32 {
    move |x| {
        fns.iter()
            .fold(x, |acc, f| f(acc))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nasty_test() {
        let f1 = |x| x * 100;
        let mut vec = Vec::new();
        let f2 = move |v1, v2| {
            vec.push(v1 + v2);
            let val = vec[0];
            std::mem::drop(vec);
            val
        };
        let val = super::wrap_call(f1, f2);
        assert_eq!(val, 300);
    }

    #[test]
    fn counter_basic() {
        let mut c = make_counter(10);
        assert_eq!(c(), 10);
        assert_eq!(c(), 11);
        assert_eq!(c(), 12);
        let mut c2 = make_counter(-3);
        assert_eq!(c2(), -3);
        assert_eq!(c2(), -2);
        assert_eq!(c(), 13); // niezależne liczniki
    }

    #[test]
    fn sum_squares_odd_cases() {
        let empty: &[u32] = &[];
        assert_eq!(sum_squares_odd_loop(empty), 0);
        assert_eq!(sum_squares_odd(empty), 0);
        let evens = [2, 4, 6];
        assert_eq!(sum_squares_odd_loop(&evens), 0);
        assert_eq!(sum_squares_odd(&evens), 0);
        let nums = [1, 2, 3, 4, 5];
        assert_eq!(sum_squares_odd_loop(&nums), 35);
        assert_eq!(sum_squares_odd(&nums), 35);
    }

    #[test]
    fn vertices_and_cycles() {
        let edges = [(1, 2), (2, 1), (3, 4), (4, 3), (5, 5), (2, 3)];
        let v_loop = vertices_loop(&edges);
        let v_iter = vertices(&edges);
        assert_eq!(v_loop, v_iter);
        assert_eq!(v_loop, vec![1, 2, 3, 4, 5]);
        let c_loop = cycles_2_loop(&edges);
        let c_iter = cycles_2(&edges);
        assert_eq!(c_loop, c_iter);
        assert_eq!(c_loop, vec![1, 2, 3, 4]);
    }

    #[test]
    fn cycles_2_duplicates() {
        let edges = [(1, 2), (2, 1), (1, 2), (2, 1), (2, 2)];
        assert_eq!(cycles_2_loop(&edges), vec![1, 2]);
        assert_eq!(cycles_2(&edges), vec![1, 2]);
    }

    #[test]
    fn empty_graph() {
        let edges: [(u32, u32); 0] = [];
        assert_eq!(vertices_loop(&edges), Vec::<u32>::new());
        assert_eq!(vertices(&edges), Vec::<u32>::new());
        assert_eq!(cycles_2_loop(&edges), Vec::<u32>::new());
        assert_eq!(cycles_2(&edges), Vec::<u32>::new());
    }

    #[test]
    fn primes_examples() {
        assert_eq!(primes_loop(0), Vec::<u32>::new());
        assert_eq!(primes(0), Vec::<u32>::new());
        assert_eq!(primes_loop(2), Vec::<u32>::new());
        assert_eq!(primes(2), Vec::<u32>::new());
        assert_eq!(primes_loop(3), vec![2]);
        assert_eq!(primes(3), vec![2]);
        assert_eq!(primes_loop(10), vec![2, 3, 5, 7]);
        assert_eq!(primes(10), vec![2, 3, 5, 7]);
        assert_eq!(primes_loop(30), vec![2, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
        assert_eq!(primes(30), vec![2, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
    }

    #[test]
    fn primes_large_count() {
        let p100 = primes(100);
        assert_eq!(p100.len(), 25);
        assert_eq!(p100.last(), Some(&97));
        assert_eq!(p100, primes_loop(100));
    }

    #[test]
    fn wrap_call_fn_ptr() {
        fn times2(x: u32) -> u32 {
            x * 2
        }
        let val = wrap_call(times2, |a, b| a + b);
        assert_eq!(val, 6); // 2*1 + 2*2 = 2 + 4 = 6
    }

    #[test]
    fn rle_basic_and_edges() {
        assert_eq!(run_length_encode_loop(&[]), Vec::<(u32, usize)>::new());
        assert_eq!(run_length_encode(&[]), Vec::<(u32, usize)>::new());
        assert_eq!(run_length_encode_loop(&[7]), vec![(7, 1)]);
        assert_eq!(run_length_encode(&[7]), vec![(7, 1)]);
        let data = [1, 1, 2, 2, 2, 1];
        let expect = vec![(1, 2), (2, 3), (1, 1)];
        assert_eq!(run_length_encode_loop(&data), expect);
        assert_eq!(run_length_encode(&data), expect);
    }

    #[test]
    fn rle_varied_runs() {
        let data = [3, 3, 3, 3, 2, 2, 9, 9, 9, 1, 1, 1, 1, 1];
        let expect = vec![(3, 4), (2, 2), (9, 3), (1, 5)];
        assert_eq!(run_length_encode_loop(&data), expect);
        assert_eq!(run_length_encode(&data), expect);
    }

    #[test]
    fn compose_all_identity_and_order() {
        fn add1(x: i32) -> i32 {
            x + 1
        }
        fn times2(x: i32) -> i32 {
            x * 2
        }
        fn square(x: i32) -> i32 {
            x * x
        }

        let id_iter = compose_all(&[]);
        let id_loop = compose_all_loop(&[]);
        assert_eq!(id_iter(42), 42);
        assert_eq!(id_loop(42), 42);

        // Zastosowanie w kolejności: add1, times2, square
        let f_iter = compose_all(&[add1, times2, square]);
        let f_loop = compose_all_loop(&[add1, times2, square]);
        // (((3 + 1) * 2) ^2) = (4*2)^2 = 8^2 = 64
        assert_eq!(f_iter(3), 64);
        assert_eq!(f_loop(3), 64);

        // Odwrócenie kolejności daje inny wynik
        let g_iter = compose_all(&[square, times2, add1]);
        assert_eq!(g_iter(3), ((3 * 3) * 2) + 1);
    }

    #[test]
    fn compose_all_matches_loop() {
        fn f1(x: i32) -> i32 {
            x - 5
        }
        fn f2(x: i32) -> i32 {
            x * 3
        }
        fn f3(x: i32) -> i32 {
            x + 10
        }
        let funcs = [f1, f2, f3];
        let c1 = compose_all(&funcs);
        let c2 = compose_all_loop(&funcs);
        for x in [-10, -1, 0, 1, 7, 20] {
            assert_eq!(c1(x), c2(x));
        }
    }
}

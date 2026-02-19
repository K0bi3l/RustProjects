#![feature(explicit_tail_calls)]

fn endless_counter(n: u64) -> ! {
    if n % 1_000_000 == 0 {
        println!("Licznik: {}", n);
    }

    //endless_counter(n + 1)
    become endless_counter(n + 1);
}

fn ping(n: u64 ) -> u64 {
    if n == 1_000 {
        println!("ping!");
        return n;
    }
    become pong(n + 1)

}

fn pong(n: u64) -> u64 {
    if n == 1_000 {
        println!("pong!");
        return n;

    }
     become ping(n + 1)
}

fn main() {
    //endless_counter(1);
    let n = ping(1);
}

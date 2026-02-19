use std::collections::BTreeSet;
use std::num::NonZero;
use std::hint::black_box;
use std::time::Instant;
use std::net::TcpListener;
use std::net::TcpStream;
use std::io::{ Read, Write};
use std::io;
use std::path::PathBuf;
use std::fs;
use std::str::FromStr;

fn main() {
    assert_sorted(&[1,2,3]);
    //assert_sorted(&[3,2,3]);

    let now = Instant::now();
    benchmark_sorted();
    let time = now.elapsed();
    let miliseconds = time.as_secs_f64() * 1000.0;
    println!("Elapsed time: {:?}", miliseconds);

    let listener = TcpListener::bind("127.0.0.1:9000").unwrap();
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                if let Err(e) = handle_client(stream) {
                    eprintln!("Error handling client: {}", e);
                }
            }
            Err(e) => eprintln!("Connection error: {}", e),
        }
    }
}
fn benchmark_sorted() {
    for i in 1..=100 {
        black_box(divisors(NonZero::new(i).unwrap()));
    }
}

fn divisors(n: NonZero<u32>) -> BTreeSet<u32> {
    let mut set = BTreeSet::new();
    for i in 1..= n.get() / 2 {
        if n.get().is_multiple_of(i) {
            set.insert(i);
        }
    }
    set
}

fn assert_sorted(buf: &[i32]) {
    let iter  = buf.windows(2);
    for i in iter {
        if i[0] > i[1] {
            panic!("{:?} Tablica nieposortowana!", buf);
        }
    }
}

fn bulk_write(stream: &mut TcpStream, buf: &[u8]) -> io::Result<()> {
    let mut written = 0;
    while written < buf.len() {
        let c = stream.write(&buf[written..])?;
        if c == 0 {
            return Err(io::Error::new(io::ErrorKind::WriteZero, "failed to write"));
        }
        written += c;
    }
    stream.flush()
}

fn bulk_read(stream: &mut TcpStream, size: usize) -> io::Result<Vec<u8>> {
    let mut buf = vec![0; size];
    let mut count = 0;

    while count < size {
        let n = stream.read(&mut buf[count..])?;
        if n == 0 {
            break;
        }
        count += n;
    }
    buf.truncate(count - 2);
    Ok(buf)
}

fn handle_client(mut stream: TcpStream) -> io::Result<()> {
    let size = 100;
    let buf = bulk_read(&mut stream, size)?;

    let path = match String::from_utf8(buf) {
        Ok(s) => match PathBuf::from_str(&s) {
            Ok(p) => p,
            Err(_) => {
                bulk_write(&mut stream, b"Bad path\n")?;
                return Ok(());
            }
        },
        Err(_) => {
            bulk_write(&mut stream, b"Bad path\n")?;
            return Ok(());
        }
    };

    let entries = match fs::read_dir(&path) {
        Ok(e) => e,
        Err(_) => {
            bulk_write(&mut stream, b"Bad directory\n")?;
            return Ok(());
        }
    };

    for entry in entries.flatten() {
        if let Some(name) = entry.file_name().to_str() {
            bulk_write(&mut stream, name.as_bytes())?;
            bulk_write(&mut stream, b"\n")?;
        }
    }
    Ok(())
}
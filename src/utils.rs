use std::env;
use std::error::Error;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::ops::{Rem, Sub};

pub fn custom_not_implemented<T>() -> Result<T, Box<dyn Error>> {
    Err("Not implemented".into())
}

pub trait DaySolution {
    fn solve1(&self, input: &str) -> Result<String, Box<dyn Error>>;
    fn solve2(&self, input: &str) -> Result<String, Box<dyn Error>>;
}

pub fn read_input(id: u32) -> Result<String, Box<dyn Error>> {
    let base = env::var("CARGO_MANIFEST_DIR")?;
    let filename = format!("{:02}-input", id);
    let fp = Path::new(&base).join("inputs").join(filename);
    let mut x = File::open(fp)?;
    let mut res = String::new();
    x.read_to_string(&mut res)?;
    Ok(res)
}

pub fn run_wrapper<>(
    id: u32,
    sol: &impl DaySolution,
) -> Result<(), Box<dyn Error>> {
    let input = read_input(id)?;
    println!("Solution for part 1:\n{}", sol.solve1(&input).unwrap_or_else(|e| {
        e.to_string()
    }));
    println!("Solution for part 2:\n{}", sol.solve2(&input).unwrap_or_else(|e| {
        e.to_string()
    }));
    Ok(())
}

pub fn gcd_std<T>(mut a: T, mut b: T) -> T
where
    T: Copy + Default + PartialOrd + Rem<Output = T> + Sub<Output = T>,
{
    let zero = T::default(); // 0 for all primitive integers
    while b != zero {
        let remainder = a % b;
        a = b;
        b = remainder;
    }
    if a < zero {
        zero - a
    } else {
        a
    }
}
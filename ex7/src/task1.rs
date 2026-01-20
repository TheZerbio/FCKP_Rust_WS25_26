use std::sync::{Arc, Mutex};
use std::time::Instant;
use rayon::iter::{IntoParallelIterator, ParallelIterator};

pub fn task1(){
    let sum = Arc::new(Mutex::new(0u64));
    let numbers = 0..10_000_000;
    let start = Instant::now();
    numbers.into_par_iter().for_each(|num| {
        *sum.lock().unwrap() += num;
    });
    let dur1 = start.elapsed();
    println!("Old| Result:{} in {}ms", *sum.lock().unwrap(),dur1.as_millis());

    let numbers = 0..10_000_000;
    let start = Instant::now();
    let sum = numbers.into_par_iter().sum::<u64>();
    let dur2 = start.elapsed();
    println!("New| Result:{} in {}ms", sum, dur2.as_millis());
    let speedup = dur1.as_nanos()/dur2.as_nanos();
    println!("Speedup: {}", speedup)
}
use std::{sync::mpsc, thread};
use rand::Rng;
fn partial_sum(
    data: Vec<u32>,
    num_threads: usize,
    tx: mpsc::Sender<u32>) {
    thread::scope(|scope| {
        // Compute several partial sums in parallel.
        // Create as many threads as are specified in num_threads.
        // Divide data as evenly as possible between the threads.
        // Use the sender from the channel (tx) to return the
        // partial sums to main.
        let blocksize = data.len() / num_threads;
        let overflow = data.len() % num_threads;
        for i in 0..num_threads {
            let mut currblocksize = blocksize;
            if (i == num_threads - 1){
                currblocksize = blocksize+overflow;
            }
            let start = i*blocksize;
            let end = start + currblocksize;
            let mut local_data: Vec<u32> = data[start..end].to_vec();
            let ltx = tx.clone();
            scope.spawn(move || {
                let mut sum = 0;
                for i in local_data.iter_mut(){
                    sum += *i;
                }
                println!("Thread {i} summed from {start} to {end} and got {sum}");
                ltx.send(sum).unwrap();
            });
        }
    });

}
// do not change anything in main
pub fn task3() {
    let data = (1..11).collect();
    let (tx, rx) = mpsc::channel();
    partial_sum(data, rand::rng().random_range(2..4), tx);
    let sum: u32 = rx.into_iter().sum();
    println!("Main thread summed to {sum}");
    assert_eq!(sum, 55);
}
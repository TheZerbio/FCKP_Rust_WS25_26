use rayon::prelude::*;
use std::sync::mpsc::sync_channel;
use std::sync::{Arc, Mutex};
use std::thread;
use rayon::ThreadPoolBuilder;

pub fn task3(full_output:bool) {
    // Create an MPSC channel (Rendezvous).
    let (tx, rx) = sync_channel(0);

    // We don't strictly need to wrap RX in a Mutex if we use a library like crossbeam,
    // but for std::sync::mpsc (Single Consumer), we must wrap it to share it.
    let rx = Arc::new(Mutex::new(rx));

    let poolsize = rayon::current_num_threads();
    println!("Pool size is: {}", poolsize);

    // --- FIX: Spawn a separate thread to handle the Producer Pool ---
    // This allows the main thread to immediately move on to the Consumer Pool.
    let producer_handle = thread::spawn(move || {
        let tp_prod = ThreadPoolBuilder::new()
            .num_threads(poolsize / 2)
            .build()
            .unwrap();

        tp_prod.install(move || {
            (0..10_000).into_par_iter().for_each(|i| {
                if(full_output){
                    println!("Producer sent: {}", i); // Commented out to reduce I/O noise
                }

                tx.send(i).unwrap();
            });
        });
        println!("All producers finished.");
    });

    // --- Consumers run on the consumer thread (blocking until done) ---
    let consumer_Handle = std::thread::spawn(move || {
        let tp_cons = ThreadPoolBuilder::new()
            .num_threads(poolsize / 2)
            .build()
            .unwrap();

        tp_cons.install(move || {
            (0..10_000).into_par_iter().for_each(|_| {
                // Note: The Mutex here makes the consuming effectively serial!
                let item = rx.lock().unwrap().recv().unwrap();
                if(full_output){
                    println!("Consumer received: {}", item);
                }
            });
        });
        println!("All consumers finished.");
    });




    // Wait for the threads to join (clean up).
    producer_handle.join().unwrap();
    consumer_Handle.join().unwrap();

    println!("Finished.");
}
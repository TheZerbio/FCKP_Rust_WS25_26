use std::{thread, time::Duration};

pub fn task2() {
    thread::scope(|s|{
        let thread_1 = s.spawn(|| {
            thread::sleep(Duration::from_millis(200));
            println!("hello␣from␣thread␣1");
        });
        let thread_2 = s.spawn(|| {
            thread::sleep(Duration::from_millis(50));
            println!("hello␣from␣thread␣2");
        });
    });
    println!("all␣threads␣completed");
}
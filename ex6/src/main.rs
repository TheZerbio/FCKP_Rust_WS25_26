use crate::task2::task2;
use crate::task3::task3;

mod task1;
mod task2;
mod task3;

fn main() {
    println!("Running task1 ...");
    task1::t1::run();
    println!("--- Done ---\n");

    println!("Running task2 ...");
    task2();
    println!("--- Done ---\n");

    println!("Running task3 ...");
    task3();
    println!("--- Done ---\n");
}

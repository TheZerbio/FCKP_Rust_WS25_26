pub mod t1{
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::thread::JoinHandle;

    pub(crate) fn run() {
        let counter = Arc::new(Mutex::new(0));

        let mut handles:Vec<JoinHandle<()>> = Vec::new();

        for _ in 0..10 {
            let counter = Arc::clone(&counter);
            let handle = thread::spawn(move || {
                let num = counter;
                let mut muxg = num.lock().unwrap();
                *muxg += 1;
            });
            handles.push(handle);
        }

        for handle in handles {
            handle.join().unwrap();
        }
        assert_eq!(10, *counter.lock().unwrap());
    }
}
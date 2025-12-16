mod Graph;

use itertools::Itertools;

fn main1() {
    let sqrt = | x | {
        if (x<0.0){
            return Err(x);
        }
        Ok::<f64,f64>(f64::sqrt(x))
    };
    assert_eq!(Ok(4.0), sqrt(16.0));
    assert!(sqrt(-16.0).is_err());
}

fn call_twice2<F: Fn()>(f: F) {
    f();
    f();
}
fn main2() {
    let greet = || println!("Hello!");
    call_twice2(greet);
}

fn call_twice<F: FnMut()>(mut f: F) {
    f();
    f();
}
fn main3() {
    let v = ["Hello", "World"];
    let mut iter = v.iter();
    let greet = || println!("{}",iter.next().unwrap());
    call_twice(greet);
}

fn main4() {
    let numbers: Vec<f64> = vec![-16.0, -4.0, 4.0, 16.0];
    let mut res = 0.0;
    numbers.iter().for_each(|x| {
        let sqrt = x.sqrt();
        if !sqrt.is_nan() {
            res += sqrt;
        }
    });
    assert_eq!(6.0, res);
}

fn main5() {
    let mut numbers: Vec<f64> = vec![-16.0, -4.0, 4.0, 16.0];
    let mut res = 0.0;
    let mut count = 0;
    numbers.iter_mut().for_each(|number| {
        if *number > 0.0 {
            res += *number;
            count += 1;
        }
    });
    res /= count as f64;
}

//Todo: 2.3
fn main() {
    let collection = [
        ("Max",5),
        ("Max", 7),
        ("Lisa",3),
        ("Eva",2),
        ("Eva",9),
    ];
    let aggr = collection.into_iter()
        .chunk_by(|&(n,v)| n)
        .into_iter()
        .map(|(n,val_iter)| {
            (n,val_iter.map(|(_,v)| v).sum::<i32>())
        })
        .collect_vec();

    println!("{aggr:?}");
}
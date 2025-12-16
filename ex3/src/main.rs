enum Grade {
    // primary and lower sencondary (1, 2, 3, 4, 5, 6)
    PLS(u8),
    // upper secondary (15, ..., 0)
    US(u8),
    // tertiary (1.0, 1.3, ..., 5.0)
    T(f32)
}

fn  main2() {
    let grade = Grade::T(2.3);
    match grade {
        Grade::PLS(g) if g<1||g>6 => println!("invalid␣grade"),
        Grade::US(g) if g<0||g>15 => println!("invalid␣grade"),
        Grade::T(g) if !(1.0..=5.0).contains(&g) => println!("invalid␣grade"),
        Grade::PLS(g) if g>=5 => println!("failed"),
        Grade::US(g) if g<=4 => println!("failed"),
        Grade::T(g) if g>4.0 => println!("failed"),
        Grade::PLS(g) => println!("passed"),
        Grade::US(g) => println!("passed"),
        Grade::T(g) => println!("passed"),
    }
}
use std::rc::Rc;

enum E<'a>{
    //Item(Rc<E>)  c++ style sharedpointer
    Item(Box<E<'a>>),  //Confines the space to a pointer
    //Item(&'a E<'a>)
}

fn main() {
    let grade = Grade::T(2.3);
    match grade {
        Grade::PLS(0|7..)  => println!("invalid␣grade"),
        Grade::US(16..) => println!("invalid␣grade"),
        Grade::T(..1.0|5.001..) => println!("invalid␣grade"),
        Grade::PLS(5..=6) => println!("failed"),
        Grade::US(0..4) => println!("failed"),
        Grade::T(5.0..) => println!("failed"),
        Grade::PLS(..5) => println!("passed"),
        Grade::US(..=15) => println!("passed"),
        Grade::T(_) => println!("passed"),
    }
}

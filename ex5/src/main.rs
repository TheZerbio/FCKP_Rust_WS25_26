use std::ops::Deref;
use std::ptr::NonNull;

fn main() {
    let main = MyRc::new(5);
    println!("Main Target references: {:?}", main.get_ref_count());
    let copy = main.clone();
    assert_eq!(*copy,5);
    println!("Main Target references: {:?}", main.get_ref_count());
    let copycopy = copy.clone();
    println!("Main Target references: {:?}", main.get_ref_count());
    drop(main);
    println!("Copy Target references: {:?}", copy.get_ref_count());
    drop(copycopy);
    println!("Copy Target references: {:?}", copy.get_ref_count());
    drop(copy)
}

struct MyRc<T>{
    //target: NonNull<MyBox<T>>
    target: *mut MyBox<T>
}

struct MyBox<T>{
    content: T,
    refcount: i32
}

impl <T> MyRc <T>{
    pub fn new(t: T) -> MyRc<T>{
        let mybox = MyBox{content: t,refcount: 1};
        let bx = Box::new(mybox);
        //return MyRc{target: NonNull::new(Box::into_raw(bx)).unwrap()};
        return MyRc{target: Box::into_raw(bx)}
    }

    pub fn get_ref_count(&self) -> i32{
        unsafe {(*self.target).refcount}
    }

    pub fn get_content(&self) -> &T{
        unsafe {&(*self.target).content}
    }
}

impl <T> MyBox <T>{
    fn rm_ref(&mut self){
        self.refcount -= 1;
    }
}

impl <T> Deref for MyRc<T>{
    type Target = T;

    fn deref(&self) -> &Self::Target {
        unsafe {&(*self.target).content}
    }
}

impl <T> Drop for MyRc<T>{
    fn drop(&mut self) {
        unsafe {
            (*self.target).rm_ref();
            if((*self.target).refcount<1){
                drop(Box::from_raw(self.target));
            }
        }
    }
}

impl <T> Clone for MyRc<T>{
    fn clone(&self) -> Self {
        unsafe { (*self.target).refcount+=1;}
        MyRc{target: self.target}
    }
}


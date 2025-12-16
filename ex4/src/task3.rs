trait LendingIterator{
    type Item<'a>
    where Self: 'a;
    fn next<'a> (&'a mut self) -> Option<Self::Item<'a>>;
}

struct MyIter {
    begin: usize,
    end: usize,
    current: String,
}

impl LendingIterator for MyIter {
    type Item<'a> = &'a str;
    fn next<'a>(&'a mut self) -> Option<Self::Item<'a>> {
        if self.begin < self.end {
            self.current = self.begin.to_string();
            self.begin += 1;
            Some(& self.current)
        } else {
            None
        }
    }
}
pub(crate) fn task3main() {
    let mut iter = MyIter { begin: 0, end: 10, current: String::new() };
    while let Some(item) = iter.next() {
        println!("{:?}", iter.current);
    }
}
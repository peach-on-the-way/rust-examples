// enum Option<T> {
//     Some(T),
//     None,
// }

// trait MyIterator {
//     type Item;
//     fn next(&mut self) -> Option<Self::Item>;
// }

struct MyVec(Vec<i32>);

struct IterateMyVec<'a> {
    vec: &'a MyVec,
    current_index: usize,
}

impl Iterator for IterateMyVec<'_> {
    type Item = i32;
    fn next(&mut self) -> Option<i32> {
        if self.current_index < self.vec.0.len() {
            let value = self.vec.0[self.current_index];
            self.current_index += 1;
            Some(value)
        } else {
            None
        }
    }
}

fn main() {
    let my_vec = MyVec(vec![0, 1, 2]);
    let mut iter = IterateMyVec {
        vec: &my_vec,
        current_index: 0,
    };
    loop {
        let item = match iter.next() {
            Some(item) => item,
            None => break,
        };
        println!("{item}");
    }
}

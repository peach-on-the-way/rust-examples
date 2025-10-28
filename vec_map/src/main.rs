fn main() {
    let a: Vec<i32> = vec![1, 2, 3];
    // |
    // v
    // let b = vec![10, 20, 30];

    let v = map(&a, |x| x * 10);
    println!("{:?}", v);

    let v = map(&a, |x| x * 2);
    println!("{:?}", v);

    let v = map(&a, |x| x + 1);
    println!("{:?}", v);
}

fn map(v: &Vec<i32>, f: impl Fn(i32) -> i32) -> Vec<i32> {
    let mut new_v = vec![];
    for item in v {
        let new_item = f(*item);
        new_v.push(new_item);
    }
    new_v
}

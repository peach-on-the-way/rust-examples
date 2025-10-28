fn add_one(x: i32) -> i32 {
    x + 1
}

fn main() {
    let f = add_one;
    let v = f(5);

    println!("{v}");
}

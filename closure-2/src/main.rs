// fn add_one(x: i32) -> i32 {
//     x + 1
// }

// fn mul_2(x: i32) -> i32 {
//     x * 2
// }

fn main() {
    let a = 2;
    let add_one = |x| x + a;
    let x = do_something_with_2(add_one);
    println!("{x}");

    let mul_2 = |x| x * 2;
    let y = do_something_with_2(mul_2);
    println!("{y}");
}

fn do_something_with_2(f: impl Fn(i32) -> i32) -> i32 {
    f(2)
}

// fn do_something_with_2(f: fn(i32) -> i32) -> i32 {
//     f(2)
// }

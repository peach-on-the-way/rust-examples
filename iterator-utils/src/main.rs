#[rustfmt::skip]
fn main() {
    let v = vec![1, 2, 3];
    // Same as v.iter().sum()
    let new_value = fold(
        v.into_iter(),
        0,
        |a, next| a + next,
    );
    // (((0 + 1) + 2) + 3)
    println!("{new_value}");

    let v = vec![2, 3, 4];
    // Same as v.iter().product()
    let new_value = fold(
        v.into_iter(),
        1,
        |a, next| a * next,
    );
    // (((1 * 1) * 2) * 3)
    println!("{new_value}");

    let v = vec![2, 3, 4];
    // Same as v.iter().min()
    // or v[0].min(v[1]).min(v[2])
    let new_value = fold(
        v.into_iter(),
        1,
        |a, next| a.min(next),
    );
    println!("{new_value}");
}

#[rustfmt::skip]
fn fold<T>(
    iterator: impl Iterator<Item = T>,
    start_value: T,
    f: impl Fn(T, T) -> T) -> T
{
    let mut value = start_value;
    for item in iterator {
        value = f(value, item);
    }

    value
}

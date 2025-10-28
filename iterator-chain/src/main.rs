#[rustfmt::skip]
fn main() {
    let v = vec!['a', 'b', 'c'];

    let v: Vec<char> = v.iter()
        .map(|x| *x as u8)
        .filter(|x| *x >= 98)
        .map(|x| x as char)
        .collect();

    println!("{:?}", v);

    let mut new_vec = vec![];
    for x in &v {
        let x = *x as u8;

        if x < 98 {
            continue;
        }

        let x = x as char;

        new_vec.push(x);
    }

    println!("{:?}", v);
}

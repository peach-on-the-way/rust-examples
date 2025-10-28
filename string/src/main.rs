fn main() {
    let s = "ABÀ";
    let s_vec: Vec<char> = s.chars().collect();
    println!("{s_vec:?}");

    let mut chars = s.chars();

    println!("{:?}", chars.next());
    println!("{:?}", chars.next());
    println!("{:?}", chars.next());
    println!("{:?}", chars.next());

    let mut bytes = s.bytes();
    println!("{:?}", bytes.next());
    println!("{:?}", bytes.next());
    println!("{:?}", bytes.next());
    println!("{:?}", bytes.next());
    println!("{:?}", bytes.next());

    let bytes = s.as_bytes();
    println!("{:?}", bytes);
}

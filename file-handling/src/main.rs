// file system
use std::fs::File;
use std::io::Read;
use std::io::Write;

fn main() {
    // let content = read_to_string("test-file").unwrap();

    let mut file_to_read = File::open("test-file").unwrap();

    let mut buf = String::new();
    file_to_read.read_to_string(&mut buf).unwrap();
    let mut file_to_write = File::create("my-file").unwrap();
    file_to_write.write_all(b"hello").unwrap();
}

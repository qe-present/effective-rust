use std::fmt::Debug;
use std::mem::size_of;

fn main() {
    println!("thin &u16 {:?}", size_of::<&u16>());
    println!("fat &[u8] {}", size_of::<&[u8]>());
    println!("fat &dyn Debug {:?}", size_of::<&dyn Debug>());
}
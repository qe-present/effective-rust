use std::fmt::Debug;

pub trait Sort{
    fn sort(&mut self);
}
// Marker trait to indicate that a [`Sort`] sorts stably.
pub trait StableSort:Sort{}
impl<T:Ord> Sort for Vec<T>{
    fn sort(&mut self) {
        <[T]>::sort(self);
    }
}
pub fn dump_sorted<T>(mut collection:T)
where
    T:Sort+IntoIterator,
    T::Item:Debug,
{
    collection.sort();
    for item in collection {
        println!("{:?}",item);
    }

}
fn main() {
    let data = vec![1,3,4,5,2];
    dump_sorted(data)

}
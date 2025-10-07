pub fn modify_all(data:&mut [u32],mutator:fn(u32)->u32){
    for value in data {
        *value = mutator(*value);
    }
}
fn add2(v:u32)->u32{
    v + 2
}
fn main() {
    let mut data=vec![1,2,3];
    modify_all(&mut data,add2);
    assert_eq!(data,vec![3,4,5]);


}
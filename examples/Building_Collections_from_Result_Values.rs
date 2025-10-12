use std::num::ParseIntError;
fn parse_all(strs:&[&str]) -> Result<Vec<i32>, ParseIntError> {
    strs.iter()
        .map(|s| s.parse::<i32>())
        .collect() // 直接变成Result<Vec<i32>>
}
fn main() {
    let ok=parse_all(&["1","2"]);
    println!("{:?}", ok);
    
}
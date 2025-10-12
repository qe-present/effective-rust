use std::num::ParseIntError;

fn parse_num(strs: &[&str]) -> Result<i32, ParseIntError> {
    strs.iter()
        .map(|s| s.parse::<i32>())
        .sum()
}
fn parse_num_v2(strs: &[&str]) -> Result<i32, ParseIntError> {
    strs.iter()
        .try_fold(0,|acc,s|{
            s.parse::<i32>().map(|i| acc + i)
        })
}
fn main() {
    let data = ["1", "2", "3", "4"];
    println!("{:?}", parse_num(&data));
    println!("{:?}", parse_num_v2(&data));
}
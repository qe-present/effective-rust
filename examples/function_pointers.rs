fn sum(x: i32, y: i32) -> i32 {
    x + y
}
fn main() {
    let op:fn(i32,i32)->i32=sum;
    let op1=op;
    let op2=op1;
    // 不要依赖函数指针的相等性来判断函数是否相同，Rust 不保证这种行为是稳定或可靠的
    assert_eq!(op1, op2);

    println!("{:p}",op)



}
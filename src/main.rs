fn main() {
    let res="aasdasa".to_string();
    println!("{:p}",res.as_ptr());
    println!("{:p}", &res);
}
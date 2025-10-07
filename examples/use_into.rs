use std::fmt;
#[derive(Debug,Copy,Clone)]
pub struct Meter(f64);

/// 实现了From<f64>，就自动获得Into<Meter>
impl From<f64> for Meter {
    fn from(m:f64) -> Meter {
        Meter(m)
    }
}
impl Meter{
    pub fn add_two(&mut self){
        self.0 += 2.0;
    }
}
impl fmt::Display for Meter{
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result{
        write!(f, "{:.2}m",self.0)
    }
}
fn measure<T:Into<Meter>>(length: T){
    let length: Meter = length.into();
    println!("length={}",  length);
}

fn main() {
    // 使用Into<Meter>
    let m1:Meter = 3.5.into();
    println!("m1={}", m1);
    // 函数参数也接受Into<Meter>
    measure(5.0);
    measure(Meter(10.0));


}
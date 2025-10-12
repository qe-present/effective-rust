use std::time::Instant;

trait Shape{
    fn area(&self)->f64;
}
struct Circle{
    radius : f64,
}
impl Shape for Circle {
    fn area(&self)->f64{
        std::f64::consts::PI*(self.radius * self.radius)
    }
}
struct Rectangle{
    width : f64,
}
impl Shape for Rectangle {
    fn area(&self)->f64{
        self.width * self.width
    }
}
fn sum_area_generic<T:Shape>(shape:&[T])->f64{
    shape.iter().map(|s|s.area()).sum()
}
fn sum_area_dyn(shape:&[&dyn Shape])->f64{
    shape.iter().map(|s|s.area()).sum()
}
fn main() {
    let n = 1_000_000;
    let c = Circle { radius: 1.0 };
    let r = Rectangle { width: 2.0 };

    // 1. 泛型路径：只能放同一种类型，因为编译期要单态化
    let circles: Vec<Circle> = (0..n).map(|_| Circle { radius: 1.0 }).collect();
    let t0 = Instant::now();
    let _: f64 = sum_area_generic(&circles);
    println!("generic (static) 耗时 {:?}", t0.elapsed());

    // 2. trait 对象路径：可以把 Circle & Rectangle 混在一个切片里
    let mixed: Vec<&dyn Shape> = vec![&c, &r, &c, &r];
    let t1 = Instant::now();
    let _: f64 = sum_area_dyn(&mixed);
    println!("dyn (dynamic)   耗时 {:?}", t1.elapsed());

    // 3. 体积对比：把下面两行分别打开编译，看二进制大小
    // let _ = sum_area_generic(&circles);
    // let _ = sum_area_dyn(&[&c]);
}
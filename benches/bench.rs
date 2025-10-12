// benches/bench.rs
use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;
trait Shape { fn area(&self) -> f64; }
struct Circle(f64);
impl Shape for Circle { fn area(&self) -> f64 { std::f64::consts::PI * self.0 * self.0 } }

// 1. 泛型：静态分派
#[inline]
fn sum_generic<T: Shape>(s: &[T]) -> f64 {
    s.iter().fold(0.0, |acc, x| acc + x.area())
}

// 2. trait 对象：动态分派
#[inline]
fn sum_dyn(s: &[&dyn Shape]) -> f64 {
    s.iter().fold(0.0, |acc, x| acc + x.area())
}

fn bench_group(c: &mut Criterion) {
    const LEN: usize = 1_000;
    // 提前把数据准备好，计时之外
    let vec_circle: Vec<Circle> = (0..LEN).map(|i| Circle(i as f64)).collect();
    let vec_dyn: Vec<&dyn Shape> = vec_circle.iter().map(|c| c as &dyn Shape).collect();

    c.bench_function("static", |b| {
        b.iter(|| black_box(sum_generic(black_box(&vec_circle))))
    });
    c.bench_function("dynamic", |b| {
        b.iter(|| black_box(sum_dyn(black_box(&vec_dyn))))
    });
}

criterion_group!(benches, bench_group);
criterion_main!(benches);
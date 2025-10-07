use rayon::prelude::*;
fn main() {
    // 1. 过滤 + 收集
    let data=[1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16];
    let res=data.iter()
        .filter(|&x|x % 2==0)
        .map(|x| x*2)
        .collect::<Vec<_>>();
    println!("1__{:?}", res);
    //2. 求和
    let mut sum=0;
    sum=data.iter().sum();
    println!("sum={}",sum);
    //3 查找最大
    let max=data.iter().copied().max().unwrap_or(i32::MIN);
    println!("max={}", max);
    //4 按条件计数
    let count=data.iter().filter(|&&x|x>10).count();
    println!("count={}", count);
    //5. 扁平化二维数组
    let matrix=[
        [1,2],
        [2,3],
    ];
    let a=matrix.iter().flatten().copied().collect::<Vec<i32>>();
    println!("a={:?}", a);
    // 并行加速
    let sum=data.par_iter().sum::<i32>();
    println!("sum={}", sum);
    // 短路搜索
    let found=data.iter().copied().find(|&x| x>10);
    println!("found={:?}", found);
}
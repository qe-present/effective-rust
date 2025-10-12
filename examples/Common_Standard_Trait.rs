use std::collections::{BTreeSet,HashMap};
use std::fmt::Display;

#[derive(
    Copy,Clone,Debug, // 复制+调式
    PartialEq,Eq,PartialOrd,Ord,Hash, // 相等+排序+哈希
    Default  // 默认值
)]
enum MyBoolOption{
    #[default]
    Off,
    On
}
impl Display for  MyBoolOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            &MyBoolOption::Off => write!(f, "off"),
            &MyBoolOption::On => write!(f, "on"),
        }
    }
}
fn main() {
    // Default
    let mut state=MyBoolOption::default();
    println!("default {:?}", state);
    // Copy
    let snapshot=state;
    println!("copy {:?}", snapshot);
    // Clone
    let cloned=snapshot.clone();
    println!("克隆 {:?}", cloned);
    // PartialEq/Eq——分支判断
    if state==MyBoolOption::Off{
        println!("分支：Off");
    }
    // Hash——当kay用
    let mut map=HashMap::new();
    map.insert(state, 42);
    println!("map查找 {:?}",map.get(&MyBoolOption::Off) );
    // PartialOrd/Ord ——排序&去重
    let mut set=BTreeSet::new(); //需要Ord
    set.insert(MyBoolOption::On);
    set.insert(MyBoolOption::Off);
    set.insert(MyBoolOption::On);
    println!("set={:?}",set);
    // Display
    println!("display {}",state)
}
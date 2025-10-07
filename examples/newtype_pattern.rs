#[derive(Debug,Clone,Copy,PartialEq,Eq,Hash)]
pub struct UserId(u64);
#[derive(Debug,Clone,Copy,PartialEq,Eq,Hash)]
pub struct ProductId(u64);
#[derive(Debug,Clone,Copy,PartialEq,Eq,Hash)]
pub struct OrderId(u64);
impl UserId {
    pub fn new(raw:u64)->Option<Self>{
        if raw>0 {Some(UserId(raw))} else {None}
    }
}
impl OrderId {
    pub fn new(raw:u64)->Option<Self>{
        if raw>1_000_000 {Some(OrderId(raw))} else {None}
    }
    pub fn inner(&self)->u64{
        self.0
    }
}
#[derive(Debug)]
struct Order;
fn query_order(user_id: UserId,order_id: OrderId)->Option<Order>{
    println!("query_order");
    println!("user_id={:?}",user_id);
    println!("order_id={:?}",order_id);
    None
}
fn main() {
    let u = UserId::new(42).expect("无效用户");
    let o = OrderId::new(1_500_000).expect("无效订单");
    query_order(u, o); // ✅ 正确

}
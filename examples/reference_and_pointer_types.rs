use std::cell::RefCell;
use std::rc::Rc;

struct Node{
    value:i32,
    next:Option<Box<Node>>,
    parent: *mut Node
}
fn main() {
    // 1. 引用，编译器保证唯一可变
    let mut a=Node{
        value:1,
        next:None,
        parent:std::ptr::null_mut()
    };
    let ra=&mut a;
    ra.value+=10;
    // 2. 裸指针，需要unsafe，且不做任何检查
    let ptr=&mut a as *mut Node;
    unsafe {
        (*ptr).value+=100;
        println!("通过裸指针修改后 {}",(*ptr).value);
    }
    // 3。Rc<RefCell<T>>：运行时检查，可多所有者
    let shared1=Rc::new(RefCell::new(Node{
        value:42,
        next:None,
        parent:std::ptr::null_mut()
    }));
    let shared2=Rc::clone(&shared1);
    shared1.borrow_mut().value+=5;
    println!("shared2 的值是 {}",shared2.borrow().value);
}
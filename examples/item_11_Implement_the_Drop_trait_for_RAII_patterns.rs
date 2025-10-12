use std::slice;
use libc::{c_void, malloc, free};
struct RawBuffer{
    ptr:*mut u8,
    len:usize,
}
impl RawBuffer{
    fn new(len:usize)->RawBuffer{
        let ptr=unsafe{
            malloc(len) as *mut u8
        };
        if ptr.is_null() {
            panic!("malloc failed");
        }
        RawBuffer{
            ptr,len
        }
    }
    fn as_mut_slice(&mut self)->&mut [u8]{
        unsafe {
            slice::from_raw_parts_mut(self.ptr, self.len)
        }
    }
}
impl Drop for RawBuffer{
    fn drop(&mut self){
        println!("drop");
        unsafe{
            free(self.ptr as *mut c_void);
        }
    }
}

fn main() {
    {
        let mut buffer=RawBuffer::new(1024);
        buffer.as_mut_slice().fill(0xAB);
    }
    println!("freeed")
}
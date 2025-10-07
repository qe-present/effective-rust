// as_ref 把option<Vec<u8>>变成option<&Vec<u8>>
struct InputData{
    payload:Option<Vec<u8>>,
}
impl InputData{
    pub fn encrypted(&self) -> &[u8]{
        self.payload.as_deref().unwrap_or_default()
    }
    pub fn encrypted2(&self) -> Vec<u8>{
        self.payload.as_ref().cloned().unwrap_or_default()
    }
}
fn main() {}
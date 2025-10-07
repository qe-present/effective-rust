trait Speak{
    fn speak(&self);
}
struct Dog;
struct Cat;
impl Speak for Dog{
    fn speak(&self){
        println!("woof");
    }
}
impl Speak for Cat{
    fn speak(&self){
        print!("meow meow");
    }
}
fn let_it_speak(speaker: &dyn Speak){
    speaker.speak();
}
fn main() {
    let dog = Dog{};
    let cat = Cat{};
    let_it_speak(&dog);
    let_it_speak(&cat);
}
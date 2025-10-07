trait  Shape {
    fn area(&self)->f32;
    
}
struct Rec{
    height:f32,
    width:f32
}
impl Shape for Rec {
    fn area(&self)->f32 {
        return  self.height*self.width;
    }
}
struct Circle{
    radious:f32
}
impl Shape for Circle{
    fn area(&self)->f32 {
        return  self.radious*self.radious;
    }
}
fn print_area<T:Shape>(s:T){
    print!("{}",s.area());
}

fn main(){
let rec1=Rec{
    height:10.0,
    width:2.0
};
let circle1=Circle{
radious:10.0
};
print_area(rec1);
print_area(circle1);

}
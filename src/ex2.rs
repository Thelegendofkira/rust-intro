
//implement option enum and result enum

fn main(){
    let shape_sq=shapes::square(10.0);
    println!("{}",calculate_area(shape_sq));
    for i in 1..100{
        println!("{}",i);
    }


}

enum shapes{
    square(f32),
    rectangle(f32,f32),
    circle(f32)

}
fn calculate_area(sh:shapes)->f32{
match sh {  
    shapes::circle(radious)=>3.14*radious*radious,
    shapes::rectangle(h,b )=>h*b,
    shapes::square(side)=>side*side  
}
}
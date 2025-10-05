
trait summary{
    fn summary(&self)->&String;
}
struct  User{
    username:String,
    age:u8,
    description:String
}
impl summary for User{
    fn summary(&self)->&String {
        return &self.description;
    }
}
fn main(){
let user1=User{
    username:String::from("jaideep"),
    age:22,
    description:String::from("i am an sde")
};
println!("{}",user1.summary());
}
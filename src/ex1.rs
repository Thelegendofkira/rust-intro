// --release with build helps in creating more optimised bianry oputput for production
 fn proxy_main() {
    println!("Hello, world!");
    let ans=sum(5, 3);
    println!("{}",ans);
    let sentence=String::from("Jaideep REddy");
    println!("{}",get_first_word(sentence.clone()));

println!("{}",sentence);
}

 pub fn sum(a:u32,b:u32)->u32{
    return a+b;
}

fn get_first_word(sentence:String)->String{
    let mut ans=String::from("");
    for char in sentence.chars(){
        ans.push_str(char.to_string().as_str());
        if char==' '{break;}
    }
    ans
}
fn main(){
    let gretting=String::from("jaideep");
    println!("capacity {} len {} pointer{:p}",gretting.capacity(),gretting.len(),gretting.as_ptr());
    let character=gretting.chars().nth(1);
    match character {
        Some(content)=>println!("{}",content),
        None=>println!("index out of bound")
        
    };
    println!("{}",character.unwrap());

    let mut sentence=String::from("jaideep");
    update_str(&mut sentence);
    print!("{}",sentence);
}

fn update_str(str:&mut String){
str.push_str("reddy");
}
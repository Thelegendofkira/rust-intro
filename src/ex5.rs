use std::collections::HashMap;
fn main(){
let mut input_vec=Vec::new();
input_vec.push((String::from("Jaideep"),22));
input_vec.push((String::from("abhinay"),18));
let ans=convert_to_hashmap(input_vec);
let finalans=ans.get("Jaidee");
match finalans {
    Some(content)=>print!("{}",content),
    None=>print!("no such key")
};
let vec_arr=vec![1,2,3];
let vec_itr=vec_arr.iter();
}

fn convert_to_hashmap(vec:Vec<(String,i32)>)->HashMap<String,i32>{
let mut hm=HashMap::new();
for (str,val) in vec{
    hm.insert(str,val);
}
return hm;
}
use std::path::PathBuf;
use serde::{Deserialize, Serialize, de::value::Error};
use serde_json::to_string;

#[derive(Deserialize, Serialize, Debug)]
struct TodoItem {
    id: u32,
    title:  String,
    done: bool,
}

fn get_todo_path () -> Result<PathBuf, String> {
    let mut path:PathBuf = dirs::home_dir().ok_or("pesan error".to_string())?;
    path.push( ".todos.json");
    Ok(path)

} 


fn main (){
}
    

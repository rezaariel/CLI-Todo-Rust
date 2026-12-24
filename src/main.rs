use std::{path::{self, PathBuf}, result};
use clap::builder::Str;
use serde::{Deserialize, Serialize, de::value::Error};
use serde_json::{json, to_string};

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

fn load () -> Result<Vec<TodoItem>, String> {
    let path = get_todo_path()?;
    if path.exists() {
let content = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
Ok(serde_json::from_str(&content).map_err(|e| e.to_string())?)
}
    else {
    Ok(Vec::new())
}}

fn save (todos: &[TodoItem]) -> Result<(), String>{
    let path = get_todo_path()?;
    let json =serde_json::to_string_pretty(todos).map_err(|e| e.to_string())?;
    Ok(std::fs::write(&path, json).map_err(|e| e.to_string())?)
}

fn main (){
}
    

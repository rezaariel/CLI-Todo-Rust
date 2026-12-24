use std::path::PathBuf;
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};




#[derive(Deserialize, Serialize, Debug)]
struct TodoItem {
    id: u32,
    title:  String,
    done: bool,
}

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands, 
}

#[derive(Subcommand)]
enum Commands {
    Add{title: String},
    List, 
    Done{id: u32},
    Delete{id: u32},
    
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

fn main () -> Result<(), String>{
    let cli = Cli::parse();
    let mut todos:Vec<TodoItem> = load()?;
    match cli.command {
         Commands::Add { title } => {let id = (todos.len() + 1) as u32;  
            todos.push(TodoItem{id, title, done: false}); 
            save(&todos)?;
        },
         Commands::List => {
            if todos.is_empty(){
                println!("this is empty")
            } else {
                for item in &todos  {
                    let status = if item.done{"[x]"}
                    else{
                        "[ ]"
                    };
                    println!("{} {}.{}", status, item.id, item.title )
                }
            }

         },
         Commands::Done { id} => {
            for item in &mut todos {
                if item.id == id {
                    item.done = true;
                    break;
                }
            }
            save(&todos)?;
         },
         Commands::Delete { id } => {todos.retain(|item| id != item.id);
            save(&todos)?;
        },
    };
    Ok(())
}
    

use std::env::args;
use std::fs;
use std::io::{Error};

fn main()->Result<(),Error> {
    let arguments_vector:Vec<String>=args().collect();
    if  arguments_vector.len()!=3{
        panic!("Use this format: cargon run <word_to_find> <file>")
    }
    let word_to_find=&arguments_vector[1];
    let file_name=&arguments_vector[2];
    let content=fs::read_to_string(file_name)?;
    for line in content.lines()  {
        if line.contains(word_to_find) {
            println!("{}",line);
        }
    }
    Ok(())
}
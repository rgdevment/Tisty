use std::io::Read;
fn main(){let mut s=String::new();std::io::stdin().read_to_string(&mut s).unwrap();print!("{}",tisty_markdown::html_placed(&tisty_markdown::read(&s)))}

fn main() {
    //println!("Hello, world!");

    let mut s =String::from("hello");

    s.push_str(" world!");

    println!("{}",s);


    let s1 = String::from("hello");
    let s2 = s1;

    println!("{s2}, world!");

    let mut s = String::from("hello");
    s = String::from("ahoy");

    println!("{s}, world!");

    let s1 = String::from("hello");
    let s2 = s1.clone();

    println!("s1 = {s1}, s2 = {s2}");

    let x = 5;
    let y = x;

    println!("x = {x}, y = {y}");



}


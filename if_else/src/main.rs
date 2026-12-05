fn main() {
    let num: i32 = 6;

    if num % 4 == 0 {
        println!("The number is divisible by 4");
    } else if num % 3 == 0 {
        println!("The number is divisible by 3");
    } else if num % 2 == 0 {
        println!("The number is divisible by 2");
    } else {
        println!("The number is not divisible by 4,3 or 2");
    }

    //if in let statement
    let is_even: bool = if num % 2 == 0 { true } else { false };

    println!("num is even: {}", is_even);
}

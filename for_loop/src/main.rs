fn main() {
    let arr: [i32; 5] = [10, 20, 30, 40, 50];

    for element in arr {
        println!("the value is : {element}");
    }

    // liftoff code
    for number in (1..10).rev() {
        println!("{}!", number);
    }
    println!("LIFTOFF!");
}

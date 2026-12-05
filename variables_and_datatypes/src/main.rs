fn main() {
    // mutable variables
    let mut x = 5;
    println!("The value of x is: {x}");

    x = 6;
    println!("The value of x is {x}");

    // immutable variables
    let y = 7;
    println!("The value of y is {y}");

    //constant variables
    const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
    println!("{}", THREE_HOURS_IN_SECONDS);

    //datatypes
    //scaler
    let i: i32 = 343;
    let f: f64 = 3453.3455;
    let b: bool = true;
    let c: char = 'a';
    println!("{}", i);
    println!("{}", f);
    println!("{}", b);
    println!("{}", c);

    //compound
    let mut tup: (i32, f64, u8) = (500, 6.5, 1);
    let (a, b, c) = tup;

    println!("The value of a is {}", a);
    println!("The value of b is {}", b);
    println!("The value of c is {}", c);

    let five_hundered = tup.0;
    let six_point_five = tup.1;

    tup.2 += 4;

    let one = tup.2;

    println!("{}", five_hundered);
    println!("{}", six_point_five);
    println!("{}", one);

    let arr: [i32; 5] = [1, 2, 3, 4, 5];
    let first = arr[0];
    let second = arr[1];

    println!("First element: {}", first);
    println!("Second element {}", second);
}

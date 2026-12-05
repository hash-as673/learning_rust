fn another_function(x: i32) {
    println!("{}", x);
}

fn sum_function(x: i32, y: i32) -> i32 {
    let sum: i32 = x + y;
    sum
}

fn main() {
    another_function(340);
    println!("{}", sum_function(22, 32));
}

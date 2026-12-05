const MAX_TEMP_C: f64 = 100.0;

fn main() {
    let reading = "   42.5   ";

    let reading: f64 = reading.trim().parse().expect("f64 value needed!");
    let reading = reading + 1.5;

    let mut is_safe = true;
    if reading > MAX_TEMP_C {
        is_safe = false;
    }

    println!("{reading} : {is_safe}");
}

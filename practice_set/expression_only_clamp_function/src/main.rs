fn clamp_score (score: i32, min: i32, max: i32) -> i32 {
   if score < min {
       0
   } else if score > max {
       100
   } else {
       score
   }
}

fn main() {
    let result = clamp_score(
        {
            let base = 85;
            let bonus = 25;
            base + bonus
        },
        0,
        100
    );
    println!("Clamped score: {result}");
}

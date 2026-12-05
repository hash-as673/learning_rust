fn main() {
    let tup: (u8, i16, bool, char) = (255, -12, true, 'A');
    let (a , b , c , d) = tup;
    let wrapped = a.wrapping_add(1);
    let arr : [u8;2] = [wrapped,0];

    println!("{arr:?}");
}

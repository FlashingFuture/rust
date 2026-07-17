fn main() {
    let x = 5;
    let y = 10;
    if x < y {
        println!("x is smaller");
    }
    let v = vec![1, 2, 3, 4, 5];
    println!("{:?}", v);

    println!("{}", is_empty(&v));
}

fn is_empty(v: &[i32]) -> bool {
    v.len() == 0
}

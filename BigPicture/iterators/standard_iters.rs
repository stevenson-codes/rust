fn main() {
    let sum = (1..13)
        .filter(|n| n % 2 == 0)
        .fold(0, |count, n| count + n);

    println!("sum = {}", sum)
}
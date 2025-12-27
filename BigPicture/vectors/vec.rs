fn add(n1: i32, n2: i32) -> i32 {
    n1 + n2
}

fn main() {
    let mut values = vec![3, 45];
    let mut sum = 0;

    values.push(10);
    values.push(21);

    for n in values {
        sum = add(sum, n)
    }

    println!("sum = {}", sum);
}

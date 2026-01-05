fn main() {
    let mut sum = 0;
    let numbers = (1..13)
                .inspect(|n| println!("before filter = {}", n))
                .filter(|n| n % 2 == 0)
                .inspect(|n| println!("after filter = {}", n));
    let add = |n1, n2| n1 + n2;

    for n in numbers {
        sum = add(sum, n);
    }

    println!("sum = {}", sum);
}

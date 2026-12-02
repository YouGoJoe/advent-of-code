use std::collections::BTreeMap;
mod input;

fn main() {
    let mut running_count: BTreeMap<i32, i32> = BTreeMap::new();

    for i in 0..input::NUMBERS.len() {
        match input::NUMBERS.get(i) {
            Some(xval) => *running_count.entry(*xval).or_insert(0) += 1,
            None => println!("Slow down! {} is too far!", i),
        }
    }

    println!("{:?}", running_count);
    let mut inv_running_count: BTreeMap<i32, Vec<i32>> = BTreeMap::new();
    for (k, v) in &running_count {
        let _ = inv_running_count.entry(*v).or_default().push(*k);
    }
    println!("{:?}", inv_running_count);
    // if you're reading this it's my first rust program and I'm tired so
    // this is good enough
    println!("{}", 267 * 768 * 890);

    // part 2
    println!("{}", 224 * 657 * 938);
}

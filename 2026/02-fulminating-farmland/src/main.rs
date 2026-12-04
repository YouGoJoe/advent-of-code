use std::collections::HashMap;
mod input;

fn extract_letter(chars: &[char], letter: char) -> String {
    chars
        .iter()
        .filter(|&c| *c == letter)
        .copied()
        .collect::<String>()
}

fn optimize_program(program: String) -> String {
    let program_chars: Vec<char> = program.chars().collect();
    let arrs = extract_letter(&program_chars, 'r');
    let ohs = extract_letter(&program_chars, 'o');
    let whys = extract_letter(&program_chars, 'y');
    let gees = extract_letter(&program_chars, 'g');
    let bees = extract_letter(&program_chars, 'b');
    let vees = extract_letter(&program_chars, 'v');

    return [arrs, vees, bees, gees, whys, ohs].join("");
}

fn main() {
    let waypoints: Vec<char> = "roygbvroygbv".chars().collect();

    // build score tuple
    let mut scores: HashMap<String, i32> = HashMap::new();

    for i in 0..6 {
        for j in 0..6 {
            let combined = format!(
                "{}{}",
                waypoints.get(i).unwrap(),
                waypoints.get(i + j).unwrap()
            );

            let mut score: i32 = j.try_into().unwrap();
            if j == 0 {
                score = 6;
            }
            scores.insert(combined, score);
        }
    }

    let program: String = optimize_program(format!("{}{}", "r", input::PROGRAM).clone());
    let mut final_score = 0;
    for i in 0..program.len() - 1 {
        match program.chars().nth(i) {
            Some(char_val) => {
                let combined: String =
                    format!("{}{}", char_val, program.chars().nth(i + 1).unwrap());

                // println!("{:?}", combined);
                final_score += scores.get(&combined).unwrap()
            }
            None => println!("Slow down! {} is too far!", i),
        }
    }

    println!("final score: {}", final_score);
}

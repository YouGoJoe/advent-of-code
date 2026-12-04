mod input;

fn main() {
    let rows: Vec<&str> = input::MAP.split("\n").collect();
    let mut num_squares = 0;

    for row_index in 0..rows.len() {
        let row = rows.get(row_index).unwrap();
        let map_points: Vec<char> = row.chars().collect();
        for i in 0..map_points.len() {
            let map_point_tl: &char = map_points.get(i).unwrap();
            // if '#', start checking the row for another '#'.
            // if there isn't, proceed
            if map_point_tl == &'#' {
                // if there is, start looking for equivalent hashes at row x + nspots
                for j in i + 1..map_points.len() {
                    let map_point_tr: &char = map_points.get(j).unwrap();
                    if map_point_tr == &'#' {
                        let square_size = j - i - 1;
                        let maybe_matching_row = rows.get(row_index + square_size + 1);
                        if maybe_matching_row != None {
                            let matching_row = maybe_matching_row.unwrap();
                            let map_point_bl =
                                matching_row.chars().collect::<Vec<char>>().get(i).copied();
                            let map_point_br =
                                matching_row.chars().collect::<Vec<char>>().get(j).copied();
                            if map_point_bl != None
                                && map_point_br != None
                                && map_point_bl.unwrap() == '#'
                                && map_point_br.unwrap() == '#'
                            {
                                num_squares += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    println!("Num squares: {}", num_squares)
}

use std::fs;
use std::io::BufRead;
use std::time::Instant;

fn find_squares(binding: &String) -> u32{
    let trees: Vec<&[u8]> = binding.lines().map(|line| line.as_bytes()).collect();
    let tree_len = trees.len();

    let mut sq_count = 0;
    for i in 0..tree_len {
        for j in 0 .. trees[i].len() {
            if(trees[i][j] == '.' as u8) {
                continue
            }

            //println!("enter ind: {}", j);
            for k in j + 1..trees[i].len() {
                if(trees[i][k]== '.' as u8) {
                    continue
                }

                //start main cycle
                let side = k - j;
                if(i + side >= tree_len) {
                    continue
                }

                if
                trees[i + side][j] == '.' as u8
                    ||
                    trees[i + side][k] == '.' as u8
                {
                    continue
                }

                sq_count += 1;
            }
        }
    }
    return sq_count;
}


fn find_rotated_squares(binding: &String) -> u32{
    let trees: Vec<&[u8]> = binding.lines().map(|line| line.as_bytes()).collect();
    let tree_len = trees.len();

    let mut sq_count = 0;
    for i in 0..tree_len {
        for j in 0 .. trees[i].len() {
            if(trees[i][j] == '.' as u8) {
                continue
            }

            //println!("enter ind: {}", j);
            for k in j + 1..trees[i].len() {
                let side = k - j;
                for depth in 0 .. tree_len - i {
                    if (i + depth < tree_len && trees[i + depth][k] == '.' as u8) {
                        continue
                    }

                    //start main cycle
                    if i + side + depth >= tree_len
                        || (k as i32 - depth as i32 - side as i32) < 0
                    {
                        continue
                    }

                    if
                    trees[i + depth + side][k - depth] == '.' as u8
                        ||
                        trees[i + side][k - depth - side] == '.' as u8
                    {
                        continue
                    }

                    sq_count += 1;
                    // println!("Sq found at: pos: {};{} sidelen: {} depth: {}", i, j, side, depth);
                    // println!("Corners: A({},{}) B({},{}) C({},{}) D({},{})",
                    //          i + 1, j+ 1,
                    //          i + depth + 1 , k + 1 ,
                    //          i + depth + side + 1, k - depth + 1,
                    //          i + side + 1, k - depth - side + 1 )
                }
            }
        }
    }
    return sq_count;
}



fn main() {

    let binding = fs::read_to_string("input.txt").unwrap();


    println!("{} squares", find_squares(&binding));

    let start = Instant::now();

    println!("{} squares", find_rotated_squares(&binding));
    let elapsed = start.elapsed();
    println!("Elapsed: {:?}", elapsed);
}

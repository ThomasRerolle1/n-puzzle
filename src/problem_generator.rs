use rand::Rng;

use crate::{Direction, Puzzle, PuzzleError};

pub fn generate_a_solvable_puzzle(size: usize) -> Puzzle {

    let mut puzzle = snail_pattern(size);
    
    shuffle_puzzle(&mut puzzle, 1000);
    puzzle
} 

pub fn snail_pattern(size: usize) -> Puzzle {

    let mut data = vec![0; size * size];

    let directions = [(0, 1), (1, 0), (0, -1), (-1, 0)];
    let mut dir_index = 0;
    let mut chiffre = 1;
    let max_chiffre = size * size;
    let (mut lin, mut col) = (0, 0);

    while chiffre < max_chiffre {
        data[lin * size + col] = chiffre;
        chiffre = chiffre + 1;

        let (d_lin, d_col) = directions[dir_index];
        let next_lin = lin as i32 + d_lin;
        let next_col = col as i32 + d_col;

        let touch_wall = next_lin >= size as i32 || next_lin < 0 || next_col >= size as i32 || next_col < 0;

        let already_full = if !touch_wall {
            data[next_lin as usize * size + next_col as usize] != 0
        } else {
            false
        };
        
        if touch_wall || already_full {
            dir_index = (dir_index + 1) % 4;
        }

        let (d_lin, d_col) = directions[dir_index];
        lin = (lin as i32 + d_lin) as usize;
        col = (col as i32 + d_col) as usize;

    } 
    Puzzle::new_with_data(size, data).unwrap()
}



pub fn shuffle_puzzle(puzzle: &mut Puzzle, countdown: usize) -> Result<(), PuzzleError> {
    let mut rng = rand::thread_rng();
    for i in 0..countdown {
        let m: usize = rng.gen_range(0..4);

        let direction = match m {
            0 => Direction::UP,
            1 => Direction::DOWN,
            2 => Direction::LEFT,
            3 => Direction::RIGHT,
            _ => Direction::RIGHT,
        };

        let (x, y) = puzzle.find(puzzle.empty_cell)?;
        match direction {
            Direction::UP => {
                if x > 0 { 
                    if let Ok(value_to_swap_with) = puzzle.get(x - 1, y) {
                        puzzle.set(x, y, value_to_swap_with);
                        puzzle.set(x - 1, y, puzzle.empty_cell);
                    }
                }

            },
            Direction::DOWN => {

                if x < puzzle.size  - 1{
                    if let Ok(value_to_swap_with) = puzzle.get(x + 1, y) {
                        puzzle.set(x, y, value_to_swap_with);
                        puzzle.set(x + 1, y, puzzle.empty_cell);
                    }  
                }
            },
            Direction::RIGHT => {

                if y <= puzzle.size - 1 {
                    if let Ok(value_to_swap_with) = puzzle.get(x, y + 1) {
                        puzzle.set(x, y, value_to_swap_with);
                        puzzle.set(x, y + 1, puzzle.empty_cell);
                    }
                }
            },
            Direction::LEFT => {

                if y > 0 {
                    if let Ok(value_to_swap_with) = puzzle.get(x, y - 1) {
                        puzzle.set(x, y, value_to_swap_with);
                        puzzle.set(x, y - 1, puzzle.empty_cell);
                    }
                }
            },
        } 
    
        println!("===================");
        println!("state n: {} applied direction: {:?}\n{}", i, direction, puzzle);
        println!("===================");




    }
    Ok(())
}

#[cfg(test)]
mod test {
    use crate::problem_generator::{generate_a_solvable_puzzle, snail_pattern};
    #[test]
    fn shuffle() {
       generate_a_solvable_puzzle(4); 
    }

    #[test]
    fn snail_test() {
        let puzzle = snail_pattern(2);
        println!("{}", puzzle);
    }


}

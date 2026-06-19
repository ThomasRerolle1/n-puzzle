use rand::Rng;

use crate::{PuzzleState, PuzzleError};

pub fn generate_a_solvable_puzzle(size: usize) -> PuzzleState {

    let mut puzzle = snail_pattern(size);
    
    shuffle_puzzle(&mut puzzle, 1000);
    puzzle
} 

pub fn snail_pattern(size: usize) -> PuzzleState {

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
    PuzzleState::new_with_data(size, data).unwrap()
}


pub fn shuffle_puzzle(puzzle: &mut PuzzleState, nb_of_iterations: usize) -> Result<(), PuzzleError>  {
    let mut rng = rand::thread_rng();

    let directions = [(1, 0), (0, 1), (-1, 0), (0, -1)];
    for i in 0..nb_of_iterations {
       let dir = directions[rng.gen_range(0..directions.len())];

       let (x, y) = puzzle.find(0)?;

       let (x1, y1) = (x as i32 + dir.0, y as i32 + dir.1);

       if let Ok(value_to_swap) = puzzle.get(x1, y1) {
           puzzle.set(x, y, value_to_swap);
           puzzle.set(x1 as usize, y1 as usize, 0);
       }

        println!("===================");
        println!("state n: {} applied direction: {:?}\n{}", i, dir, puzzle);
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

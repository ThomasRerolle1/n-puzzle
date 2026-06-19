use std::fmt::{self, write};

use rand::seq::SliceRandom;
pub mod puzzle;
pub mod solver;
pub mod problem_generator;

use puzzle::*;


pub fn swap(puzzle: &mut Puzzle, x: usize, y: usize, direction: Direction) -> Result<(),PuzzleError> {
    let cell_value = puzzle.get(x, y)?;
    match direction {
        Direction::LEFT => {
            let value_to_swap_with = puzzle.get(x, y - 1)?;
            if value_to_swap_with != puzzle.empty_cell {
                return Err(PuzzleError::MoveError(InvalidMove::CellIsNotEmpty));
            }
            puzzle.set(x, y - 1, cell_value);
            puzzle.set(x, y, puzzle.empty_cell);
        },
        Direction::RIGHT => {
            let value_to_swap_with = puzzle.get(x, y + 1)?;
            if value_to_swap_with != puzzle.empty_cell {
                return Err(PuzzleError::MoveError(InvalidMove::CellIsNotEmpty));
            }
            puzzle.set(x, y + 1, cell_value);
            puzzle.set(x, y, puzzle.empty_cell);

        },
        Direction::UP => {
            let value_to_swap_with = puzzle.get(x - 1, y)?;
            if value_to_swap_with != puzzle.empty_cell {
                return Err(PuzzleError::MoveError(InvalidMove::CellIsNotEmpty));
            }
            puzzle.set(x- 1, y, cell_value);
            puzzle.set(x, y, puzzle.empty_cell);

        },

        Direction::DOWN => {
            let value_to_swap_with = puzzle.get(x + 1, y)?;
            if value_to_swap_with != puzzle.empty_cell {
                return Err(PuzzleError::MoveError(InvalidMove::CellIsNotEmpty));
            }
            puzzle.set(x + 1, y, cell_value);
            puzzle.set(x, y, puzzle.empty_cell);

        },
        _ => {}
        
    };
    Ok(())
}

fn main() {
    //println!("Hello, world!");
    //println!("Enter a name");

    //let mut resp = String::new();
    //std::io::stdin().read_line(&mut resp).expect("Reading error");
    //println!("You entered: {:}", resp);


    //let mut matrix = Puzzle::new(4);
    //println!("nombre de valeurs: {}", matrix.data.len());

    //println!("get(0,0): {:?}\nget(2, 3): {:?}", matrix.get(0,0).unwrap(), matrix.get(2, 3).unwrap());
    //println!("{}", matrix);

    //swap(&mut matrix, 1, 2, Direction::LEFT);
    //swap(&mut matrix, 1, 2, Direction::UP);
    //swap(&mut matrix, 1, 2, Direction::RIGHT);
    //swap(&mut matrix, 1, 2, Direction::DOWN);

    let mut matrix = Puzzle::new_with_data(2, vec![0, 2, 1, 4]).unwrap();
    println!("{}", matrix);
}


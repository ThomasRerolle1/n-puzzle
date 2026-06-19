use std::fmt;

#[derive(Debug)]
pub enum InvalidMove {
    CellIsNotEmpty,
}

#[derive(Debug)]
pub enum PuzzleError {
    IndexOutOfBound,
    MoveError(InvalidMove),
    BadInitialData,
    ValueOutOfBound,
    ValueNotFound,
}


#[derive(Debug)]
pub enum Direction {
    LEFT,
    RIGHT,
    UP,
    DOWN,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct PuzzleState {
    pub size: usize,
    pub data: Vec<usize>,
}


impl PuzzleState {
    pub fn new(size: usize) -> PuzzleState {
        let data: Vec<usize> = (0..size*size).collect();

        Self {size, data}
    }

    pub fn new_with_data(size: usize, data: Vec<usize>) -> Result<PuzzleState, PuzzleError> {
        if data.len() != size * size {
            return Err(PuzzleError::BadInitialData);
        }
        let mut verification_vec = data.clone();

        verification_vec.sort();
        println!("verification_vec: {:?}, len: {:?}", verification_vec.clone(), verification_vec.len());
        for i in 0..verification_vec.len() {
            if verification_vec[i] != i {
                return Err(PuzzleError::BadInitialData);
            }
        }
        
        Ok(Self {size, data})
    }

    pub fn get(&self, x: i32, y: i32) -> Result<usize, PuzzleError> {
        
        if x >= self.size as i32 || y >= self.size as i32 
        || x < 0 || y < 0 {
            return Err(PuzzleError::IndexOutOfBound);
        }
        Ok(self.data[x as usize * self.size + y as usize].clone())
    }

    pub fn set(&mut self, x: usize, y: usize, value: usize) {
        self.data[x * self.size + y] = value;
    }

    pub fn find(&self, value_to_find: usize) -> Result<(usize, usize), PuzzleError> {
        let pos = &self.data.iter().position(|&n| n == value_to_find);

        match pos {
            Some(v) => {
                let x = v / self.size;
                let y = v % self.size;
                return Ok((x, y));
            },
            None => {
                println!("value to find: {}", value_to_find);   
                return Err(PuzzleError::ValueOutOfBound);
            }
        }
    }
    
    pub fn next_possible_state(&self, direction: (i32, i32)) -> Option<PuzzleState> {
        let (lin, col) = self.find(0).unwrap();
        
        let d_lin = (lin as i32) + direction.0;
        let d_col = (col as i32) + direction.1;
        
        if d_lin < 0 || d_lin as usize >= self.size || d_col < 0 || d_col as usize >= self.size {
            return None;
        }

        let mut puzzle = self.clone();

        let tmp = puzzle.get(d_lin, d_col).unwrap();
        puzzle.set(d_lin as usize, d_col as usize, 0);
        puzzle.set(lin, col, tmp);
        Some(puzzle)
    }
}

impl fmt::Display for PuzzleState {
    fn fmt(&self, f:&mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "{}", "---".repeat(self.size ))?;
        for i in 0..self.size {
            write!(f, "|")?;
            for j in 0..self.size {
                let val = self.data[(i * self.size + j) as usize];
                if j > 0 {
                    write!(f, " ")?; // le ? propage l'erreur si write! échoue
                }
                write!(f, "{:2}", val)?;
            }
            writeln!(f, "|")?; // saut de ligne après chaque rangée
        }
        writeln!(f, "{}", "---".repeat(self.size ))?;
        Ok(())    
    }
}

pub fn swap(puzzle: &mut PuzzleState, x: usize, y: usize, direction: Direction) -> Result<(),PuzzleError> {
    let cell_value = puzzle.get(x as i32, y as i32)?;
    match direction {
        Direction::LEFT => {
            let value_to_swap_with = puzzle.get(x as i32, y as i32 - 1)?;
            if value_to_swap_with != 0 {
                return Err(PuzzleError::MoveError(InvalidMove::CellIsNotEmpty));
            }
            puzzle.set(x, y - 1, cell_value);
            puzzle.set(x, y, 0);
        },
        Direction::RIGHT => {
            let value_to_swap_with = puzzle.get(x as i32, y as i32 + 1)?;
            if value_to_swap_with != 0 {
                return Err(PuzzleError::MoveError(InvalidMove::CellIsNotEmpty));
            }
            puzzle.set(x, y + 1, cell_value);
            puzzle.set(x, y, 0);

        },
        Direction::UP => {
            let value_to_swap_with = puzzle.get(x as i32 - 1, y as i32)?;
            if value_to_swap_with != 0 {
                return Err(PuzzleError::MoveError(InvalidMove::CellIsNotEmpty));
            }
            puzzle.set(x- 1, y, cell_value);
            puzzle.set(x, y, 0);

        },

        Direction::DOWN => {
            let value_to_swap_with = puzzle.get(x as i32 + 1, y as i32)?;
            if value_to_swap_with != puzzle.empty_cell {
                return Err(PuzzleError::MoveError(InvalidMove::CellIsNotEmpty));
            }
            puzzle.set(x + 1, y, cell_value);
            puzzle.set(x, y, 0);

        },
        _ => {}
        
    };
    Ok(())
}



#[cfg(test)]
mod test {
    use crate::{problem_generator::generate_a_solvable_puzzle, puzzle::PuzzleState};

    #[test]
    fn test_position() {
        let puzzle = PuzzleState::new_with_data(2, vec![0, 2, 1, 3]).unwrap();

        println!("{}", puzzle);

        let (x, y) = puzzle.find(2).unwrap();
    }

    #[test]
    fn move_empty_test() {
        let mut puzzle = generate_a_solvable_puzzle(4);





        
    }
}

use crate::{ PuzzleState, PuzzleError, problem_generator::{generate_a_solvable_puzzle, snail_pattern}, puzzle::PuzzleState };
pub mod astar;
pub mod heuristics;
pub mod idastar;
use std::{collections::{BTreeMap, BinaryHeap, HashMap, HashSet}, fmt::Binary};


pub enum Heuristic {
    ManathanDistance,
}

impl Default for Heuristic {
    fn default() -> Self {
        Heuristic::ManathanDistance
    }
}

pub enum PathFindingAlgo {
    AStar,
    IDAStar,
}

impl Default for PathFindingAlgo {
    fn default() -> Self {
        PathFindingAlgo::AStar
    }

}


#[cfg(test)]
mod test {
    use crate::{ PuzzleState, problem_generator::{generate_a_solvable_puzzle, snail_pattern}, solver::heuristics::heuristic};


}

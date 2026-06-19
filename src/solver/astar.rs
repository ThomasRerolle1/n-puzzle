use std::collections::{BinaryHeap, HashMap, HashSet};

use crate::{problem_generator::snail_pattern, puzzle::Puzzle, solver::heuristic};


//pub type PuzzleState =  Puzzle;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct PuzzleState {
    data: Vec<usize>
} 

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Node {
    pub state: Puzzle,
    pub g: usize,
    pub h: usize,
    pub prev: Option<Box<Node>>,
    pub direction: (i32, i32),
}

impl Node {
    pub fn f(&self) -> usize {
        self.g + self.h
    }
}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.f().cmp(&self.f())
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(other.f().cmp(&self.f()))
    }
}

pub fn reconstruct_path(end: Node) -> Vec<(Puzzle, (i32, i32))> {
    let mut current_node = Some(Box::new(end));
    let mut path = Vec::new(); 

    while let Some(current) = current_node {
        path.push((current.state.clone(), (current.direction)));
        current_node = current.prev.clone(); 
    }
    path.reverse();
    path
}

pub fn solve(start: Puzzle) -> Option<Vec<(Puzzle, (i32, i32))>> {
    let goal = snail_pattern(start.size);
    let directions = [(1, 0), (0, 1), (-1, 0), (0, -1)];

    let mut open_set: BinaryHeap<Node> = BinaryHeap::new(); //smart search
    let mut visited: HashSet<Puzzle> = HashSet::new();
    let mut came_from: HashMap<Puzzle, (usize, usize)> = HashMap::new();

    open_set.push(
        Node {
            state: start.clone(),
            g: 0,
            h: heuristic(&start, &goal),
            prev: None,
            direction: (0, 0),
        }
    );
    let mut nb_of_states_tested = 0;
    while let Some(current) = open_set.pop() {
        println!("nb_of_states_tested: {}", nb_of_states_tested);
        nb_of_states_tested += 1;
        if current.h == 0 {
            return Some(reconstruct_path(current));
        }

        if visited.contains(&current.state){
            continue ;
        }

        visited.insert(current.state.clone());


        for dir in directions {
            if let Some(next_state) = current.state.next_possible_state(dir) {
                if !visited.contains(&next_state) {
                    open_set.push(
                        Node {
                            state: next_state.clone(),
                            g: current.g + 1,
                            h: heuristic(&next_state, &goal),
                            prev: Some(Box::new(current.clone())),
                            direction: dir
                        }
                    );

                }
            }
            
        }
        

    }

    None



}

#[cfg(test)]
mod test {
    use std::collections::BinaryHeap;

use crate::problem_generator::generate_a_solvable_puzzle;
use crate::solver::astar::{solve, PuzzleState, Node};
use crate::solver::{heuristic, snail_pattern};
use crate::puzzle::Puzzle;

    #[test]
    fn test_nodes() {
        let mut open_set = BinaryHeap::new();

        let a = Node {
            state: Puzzle::new(3),
            g: 2,
            h: 10,
            prev: None,
            direction: (0,0),
        };

        let b = Node {
            state: Puzzle::new(3),
            g: 7,
            h: 10,
            prev: None,
            direction: (0,0),
        };

        open_set.push(b);
        open_set.push(a);

        println!("open_set: {:?}", open_set);
        println!("first elem: {:?}", open_set.pop());
        println!("first elem: {:?}", open_set.pop());
        println!("first elem: {:?}", open_set.pop());
    }


    #[test]
    fn test_2d() {
        let mut astar = Puzzle::new_with_data(2, vec![0, 1, 3, 2]).unwrap();

        println!("snail data: {:?}", snail_pattern(2).data);

        if let Some(mut res) = solve(astar) {
            for (state, dir) in res.clone() {
                println!("dir: {:?}\nstate:\n{}", dir, state);
            }

            println!("{:?}", res);
            res.reverse();
            println!("{:?}", res);
        }
    }

    #[test]
    fn test_3d() {
        let puzzle = generate_a_solvable_puzzle(4);

        println!("snail data: {:?}", snail_pattern(4).data);
        let goal = snail_pattern(4);

        let mut g = 0;
        if let Some(mut res) = solve(puzzle) {
            for (state, dir) in res.clone() {
                println!("dir: {:?}\ng: {}, h: {}\nstate:\n{}", dir, g, heuristic(&state, &goal),  state);
                g += 1;
            }

        }
    }

}



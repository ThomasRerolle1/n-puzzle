use std::collections::{BinaryHeap, HashMap, HashSet};

use crate::{problem_generator::snail_pattern, puzzle::PuzzleState, solver::heuristics::heuristic};




#[derive(Debug, Clone, Eq, PartialEq)]
pub struct NodeAStar {
    pub state: PuzzleState,
    pub g: usize,
    pub h: usize,
    pub prev: Option<Box<NodeAStar>>,
    pub direction: (i32, i32),
}

impl NodeAStar {
    pub fn f(&self) -> usize {
        self.g + self.h
    }
}

impl Ord for NodeAStar {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.f().cmp(&self.f())
    }
}

impl PartialOrd for NodeAStar {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(other.f().cmp(&self.f()))
    }
}

pub fn reconstruct_path(end: NodeAStar) -> Vec<(PuzzleState, (i32, i32))> {
    let mut current_node = Some(Box::new(end));
    let mut path = Vec::new(); 

    while let Some(current) = current_node {
        path.push((current.state.clone(), (current.direction)));
        current_node = current.prev.clone(); 
    }
    path.reverse();
    path
}

pub fn solve_astar(start: PuzzleState) -> Option<Vec<(PuzzleState, (i32, i32))>> {
    let goal = snail_pattern(start.size);
    let directions = [(1, 0), (0, 1), (-1, 0), (0, -1)];

    let mut open_set: BinaryHeap<NodeAStar> = BinaryHeap::new(); //smart search
    let mut visited: HashSet<PuzzleState> = HashSet::new();
    let mut came_from: HashMap<PuzzleState, (usize, usize)> = HashMap::new();

    open_set.push(
        NodeAStar {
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
                        NodeAStar {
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
use crate::solver::astar::{solve_astar, PuzzleState, NodeAStar};
use crate::solver::{heuristics::heuristic, snail_pattern};

    #[test]
    fn test_nodes() {
        let mut open_set = BinaryHeap::new();

        let a = NodeAStar {
            state: PuzzleState::new(3),
            g: 2,
            h: 10,
            prev: None,
            direction: (0,0),
        };

        let b = NodeAStar {
            state: PuzzleState::new(3),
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
        let puzzle = PuzzleState::new_with_data(2, vec![0, 1, 3, 2]).unwrap();

        println!("snail data: {:?}", snail_pattern(2).data);

        if let Some(mut res) = solve_astar(puzzle) {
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
        if let Some(mut res) = solve_astar(puzzle) {
            for (state, dir) in res.clone() {
                println!("dir: {:?}\ng: {}, h: {}\nstate:\n{}", dir, g, heuristic(&state, &goal),  state);
                g += 1;
            }

        }
    }

}



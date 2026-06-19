use crate::PuzzleState;
use crate::solver::heuristics::heuristic;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Node {
    pub state: PuzzleState,
    pub g: usize,
    pub h: usize,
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


pub enum Search {
    FOUND,
    THREESHOLD(usize),
}

pub fn solve_ida_star(start: Node, goal: PuzzleState) -> Option<Vec<Node>> {
    let mut seuil = start.f();
    let mut path: Vec<Node> = Vec::new();

    path.push(start.clone());

    loop {
        let result = search(&start, &goal, seuil, &mut path);

        match result {
            Search::FOUND => {return Some(path);},
            Search::THREESHOLD(next_seuil) => {
                if next_seuil == usize::MAX {
                    return None;
                }
                seuil = next_seuil;
            }
            
        }
    }
}

pub fn search(node: &Node, goal: &PuzzleState, seuil: usize, path: &mut Vec<Node>) -> Search {

    let f = node.f();

    if f > seuil {
        return Search::THREESHOLD(f);
    }

    if node.state == goal.clone() {
        return Search::FOUND;
    }

    let mut min_excess = usize::MAX;
    for neighbor in neighbors(&node, &goal) {
        if !path.iter().any(|n| n.state == neighbor.state) {
            path.push(neighbor.clone());
            match search(&neighbor, goal, seuil, path) {
                Search::FOUND => return Search::FOUND,
                Search::THREESHOLD(v) => {
                    if v < min_excess {
                        min_excess = v;
                    }
                }
            }
            path.pop();
        }


    }
    return Search::THREESHOLD(min_excess);

}


pub fn neighbors(node: &Node, goal: &PuzzleState) -> Vec<Node> {
    let dirs = [(1, 0), (0, 1), (-1, 0), (0, -1)];
    let mut neighbors = Vec::new();

    for dir in dirs {

        if (dir.0 + node.direction.0, dir.1 + node.direction.1) != (0, 0) 
            && let Some(neighbor) = node.state.next_possible_state(dir) {

            let next_node = Node {
                state: neighbor.clone(),
                g: node.g + 1,
                h: heuristic(&neighbor, &goal),
                direction: dir,

            };

            neighbors.push(next_node);
        }
        
    }
    neighbors
}


#[cfg(test)]
mod test {
    use crate::{problem_generator::{generate_a_solvable_puzzle, snail_pattern}, solver::heuristic};
    use crate::solver::idastar::Node;
    use crate::solver::idastar::ida_star;

    #[test]
    fn test_3d() {
        let puzzle = generate_a_solvable_puzzle(5);

        let goal = snail_pattern(5);
        let start_node = Node {
            state: puzzle.clone(),
            g: 0,
            h: heuristic(&puzzle, &goal),
            direction: (0, 0),
        };

        println!("snail data: {:?}", snail_pattern(5).data);

        let mut g = 0;
        if let Some(mut res) = ida_star(start_node, goal) {
            for state in res.clone() {
                println!("dir: {:?}\ng: {}, h: {}\nstate:\n{}", state.direction, g, state.h,  state.state);
                g += 1;
            }

        }
    }

}

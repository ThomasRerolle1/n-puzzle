use crate::{ Puzzle, PuzzleError, problem_generator::{generate_a_solvable_puzzle, snail_pattern} };
pub mod astar;
mod idastar;
use std::{collections::{BTreeMap, BinaryHeap, HashMap, HashSet}, fmt::Binary};


pub struct Point {
    x: usize,
    y: usize,
}

impl Point {
    fn new(x: usize, y: usize) -> Self {
        Self {x, y}
    }
}

pub fn manathan_distance(point_a: Point, point_b: Point) -> usize {
    
    let weight = point_a.x.abs_diff(point_b.x) + point_a.y.abs_diff(point_b.y);
    weight


}

pub fn heuristic(node: &Puzzle, goal: &Puzzle) -> usize {
    let mut weight: usize = 0;
    for value in &node.data {
        let (node_x, node_y) = node.find(value.clone()).unwrap();
        let (goal_x, goal_y) = goal.find(value.clone()).unwrap();

        let point_a = Point::new(node_x, node_y);
        let point_b = Point::new(goal_x, goal_y);

        weight = weight + manathan_distance(point_a, point_b);
    }
    
    weight
}

#[derive(Clone, Eq, PartialEq)]
pub struct Node {
    state: Puzzle,
    g: usize,
    h: usize,
    came_from: Option<Box<Puzzle>>,
    direction: (i32, i32) // position prise pour arriver ici
}

impl Node {
    fn f(&self) -> usize {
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
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone)]
pub struct A {
    src: Puzzle,
    goal: Puzzle,
    path: Vec<Puzzle>,
    number_of_nodes: usize,
}

impl A {
    pub fn new(size: usize) -> Self {
        let source = generate_a_solvable_puzzle(size);
        Self {
            src: source.clone(),
            goal:   snail_pattern(size),
            path: vec![source],
            number_of_nodes: 0,
        }
    }

    pub fn solve(&self) -> Option<Vec<(usize, usize)>> {
        //let directions = [(0, 1), (1, 0), (0, -1), (-1, 0)];
        //let mut open_set = BinaryHeap::new();
        //let mut visited: HashSet<Puzzle> = HashSet::new();
        //let mut came_from: HashMap<Puzzle, (usize, usize)> = HashMap::new();

        //open_set.push({
        //    Node {
        //        state: self.src.clone(),
        //        g: 0,
        //        h: heuristic(&self.src.clone(), &self.goal.clone()),
        //        came_from: None,
        //        direction: (0, 0),

        //    }
        //});

        //while let Some(current) = open_set.pop() {
        //    if current.h == 0 {

        //        todo!()
        //    }

        //    if visited.contains(&current.state) {

        //        continue;
        //    }


        //    visited.insert(&current.state);
        //    self.number_of_nodes += 1;

        //    for dir in directions {
        //        
        //    }

        //}
        None

    }

}



#[derive(Debug, Clone)]
pub struct AStar {
    source: Puzzle,
    goal: Puzzle,
    snapshots: Vec<Puzzle>,
    number_of_nodes: usize,
}


impl AStar {
    pub fn new(size: usize) -> Self {
        let mut source = generate_a_solvable_puzzle(size);
        Self {
            source: source.clone(),
            goal:   snail_pattern(size),
            snapshots: vec![source],
            number_of_nodes: 0,
        }
    }

    pub fn new_with_data(size: usize, data: Vec<usize>) -> Result<Self, PuzzleError> {
        let source = Puzzle::new_with_data(size, data)?;
        Ok(Self {
            source: source.clone(),
            goal: snail_pattern(size),
            snapshots: vec![source],
            number_of_nodes: 0,
        })
    }


    pub fn solve(&mut self) {
        let mut h = heuristic(&self.source, &self.goal);
        let mut last_dir = (0, 0);

        let mut i = 0;
        while h != 0 {
            let directions = [(0, 1), (1, 0), (-1, 0), (0, -1)];
            let current_state = self.snapshots.last().unwrap().clone();

            println!("current heuristic: {:?}", h);

            let mut possible_outcomes: BTreeMap<usize, (i32, i32)> = BTreeMap::new();
            for dir in directions {
                if (dir.0 + last_dir.0, dir.1 + last_dir.1) != (0,0) {
                
                    if let Some(next_state) = current_state.next_possible_state(dir) {
                        possible_outcomes.insert(heuristic(&next_state, &self.goal), dir);
                        println!("possible directions: {:?}", possible_outcomes);

                    }
                }
            }
            let mut best_direction: (i32, i32) = *possible_outcomes.first_key_value().unwrap().1;
            last_dir = best_direction;
            h = *possible_outcomes.first_key_value().unwrap().0;

            //if h == 0 {
            //    panic!("h est égal a 0");
            //}
            //meilleure solution pour trouver la direction.
            //




            //println!("best direction: {:?}\ncurrent state:\n{}\nnext_state:\n {}", best_direction, current_state, current_state.next_possible_state(best_direction).unwrap());
            self.snapshots.push(current_state.next_possible_state(best_direction).unwrap());

            println!("heuristic: {}\n{}", h, current_state);
            self.number_of_nodes = self.number_of_nodes + 1;

            //println!("Btreemap: {:?}", possible_outcomes);

            //println!("{:?}, snapshots_len: {:?}", self.clone().snapshots, self.clone().snapshots.len());

            i = i + 1;

        }

        println!("Nombre d'etapes: {}", self.number_of_nodes);

    }
}



#[cfg(test)]
mod test {
    use crate::{ solver::AStar, Puzzle, problem_generator::{generate_a_solvable_puzzle, snail_pattern}, solver::heuristic};

    #[test]
    fn manathan_test() {
        let random_start = generate_a_solvable_puzzle(5); 
        let solution_to_find = snail_pattern(5);

        let weight = heuristic(&random_start, &solution_to_find);

        println!("source: {}\ngoal: {}\n\nheuristic: {}", random_start, solution_to_find, weight);

        let random_start = Puzzle::new(5); 
        let solution_to_find = snail_pattern(5);

        let weight = heuristic(&random_start, &solution_to_find);


        println!("source: {}\ngoal: {}\n\nheuristic: {}", random_start, solution_to_find, weight);
    }

    #[test]
    fn solver_test() {
        let mut astar = AStar::new_with_data(2, vec![0, 1, 3, 2]).unwrap();

        println!("snail data: {:?}", snail_pattern(2).data);

        astar.solve();

        println!("last state: {}", astar.snapshots.last().unwrap());

        //println!("{}", astar);

    }
}

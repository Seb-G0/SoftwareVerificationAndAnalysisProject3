fn main() {
    // TODO: read file given as first command line arg or otherwise stdin
    let mut test_formula = vec![
        vec![1, -3, 4],
        vec![2, 3, 4],
        vec![1, 2, -4]
    ];

    let mut solver = Solver::new(&test_formula, 4);
}

#[derive(Default, Clone)]
struct DagNode {
    value: Option<bool>,
    dlevel: usize,
    clause: usize
}

struct Solver {
    formula: Vec<Vec<isize>>,
    watch: Vec<Vec<usize>>,
    dag: Vec<DagNode>,
    dlevel: usize
}

impl Solver {
    pub fn new(formula: &Vec<Vec<isize>>, nvar: usize) -> Solver {
        Solver {
            formula: formula.to_vec(),
            watch: vec![vec![]; nvar+1],
            dag: vec![DagNode::default(); nvar+1],
            dlevel: 0
        }
    }
}

/*fn solve(formula: &mut Vec<Vec<isize>>, nvar: usize) {
    let nclause = formula.len();
    // +1 on the next two lines because var indices start at 1
    let mut watch: Vec<Vec<usize>> = vec![vec![]; nvar+1];
    let mut dag: Vec<DagNode> = vec![DagNode::default(); nvar+1]; 
    let mut dlevel = 0;

    // init watchlist
    for (idx, clause) in formula.iter().enumerate() {
        if clause.len() <= 1 { continue; }
        watch[clause[0].unsigned_abs() as usize].push(idx);
        watch[clause[1].unsigned_abs() as usize].push(idx);
    }

    // handle unit clauses
    for (idx, clause) in formula.iter().enumerate() {
        if clause.len() == 1 {
            let lit = clause[0].unassigned_abs();
            let neg = clause[0] < 0;
            dag[lit] = DagNode {
                value: Some(neg), 
                dlevel: dlevel,
                clause: idx
            };
            propagate(
        }
    }
}

fn propagate(formula: &mut Vec<Vec<isize>>, watch: &mut Vec<Vec<usize>>, dag: Vec<DagNode>)*/

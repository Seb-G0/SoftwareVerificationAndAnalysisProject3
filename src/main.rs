fn main() {
    // TODO: read file given as first command line arg or otherwise stdin
    let mut test_formula = vec![
        vec![1, -3, 4],
        vec![2, 3, 4],
        vec![1, 2, -4]
    ];

    solve(&mut test_formula, 4);
}

#[derive(Debug, Clone, Copy, Default)]
enum LitVal {
    #[default]
    Unassigned,
    False,
    True
}

#[derive(Default, Clone)]
struct DagNode {
    value: LitVal,
    dlevel: usize,
    clause: usize
}

fn solve(formula: &mut Vec<Vec<isize>>, nvar: usize) {
    let nclause = formula.len();
    let mut watch: Vec<Vec<usize>> = vec![vec![]; nvar];
    let mut dag: Vec<DagNode> = vec![DagNode::default(); nvar];

    // init watchlist
    for (idx, clause) in formula.iter().enumerate() {
        if clause.len() <= 1 { continue; }
        watch[clause[0].unsigned_abs() as usize].push(idx);
        watch[clause[1].unsigned_abs() as usize].push(idx);
    }
}

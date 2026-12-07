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
    f: Vec<Vec<isize>>,
    watch: Vec<Vec<usize>>,
    dag: Vec<DagNode>,
    decisions: Vec<usize>,
    dlevel: usize,
    nclauses: usize,
    nvars: usize,
}

impl Solver {
    pub fn new(formula: &Vec<Vec<isize>>, nvars: usize) -> Solver {
        Solver {
            f: formula.to_vec(),
            watch: vec![vec![]; nvars+1],
            dag: vec![DagNode::default(); nvars+1],
            decisions: vec![],
            dlevel: 0,
            nclauses: formula.len(),
            nvars: nvars
        }
    }

    pub fn solve(&mut self) {
        // init watchlist
        for (idx, clause) in self.f.iter().enumerate() {
            if clause.len() <= 1 { continue; }
            self.watch[clause[0].unsigned_abs() as usize].push(idx);
            self.watch[clause[1].unsigned_abs() as usize].push(idx);
        }

        // handle unit clauses
        for idx in 0..self.f.len() {
            if self.f[idx].len() == 1 {
                let lit = self.f[idx][0].unsigned_abs();
                let neg = self.f[idx][0] < 0;
                self.dag[lit].value = Some(neg);
                self.dag[lit].dlevel = self.dlevel;
                self.dag[lit].clause = idx;
                if !self.propagate(idx) {
                    println!("UNSAT");
                    return;
                }
            }
        }

        loop {
            self.dlevel += 1;
            let Some(decision) = self.dag.iter().position(|node| node.value == None) else {
                println!("SAT");
                for (lit, node) in self.dag.iter().enumerate() {
                    println!("{}: {}", lit, node.value.unwrap());
                }
                return;
            };
            self.dag[decision].value = Some(true);
            self.dag[decision].dlevel = self.dlevel;
            self.dag[decision].clause = usize::MAX;
            self.decisions.push(decision);

            if !self.propagate(decision) {
                println!("UNSAT");
                return;
            }
        }
    }

    // lit is the literal to check, returns false if formula is determined to be unsat
    fn propagate(&mut self, lit: usize) -> bool {
        for i in 0..self.watch[lit].len() {
            let clause = self.watch[lit][i];
            let idx = self.f[clause].iter().position(|&x| x.unsigned_abs() ==lit).unwrap();

            // look for a replacement
            let mut replaced = false;
            for replacement_idx in 2..self.f[clause].len() {
                if self.dag[self.f[clause][replacement_idx].unsigned_abs() as usize].value != Some(false) {
                    let tmp = self.f[clause][idx];
                    self.f[clause][idx] = self.f[clause][replacement_idx];
                    self.f[clause][replacement_idx] = tmp;
                    replaced = true;
                    break;
                }
            }

            // just use first two entries in the self.f[clause] to track the two watched literals
            let other_idx = if idx == 0 {1} else {0};
            let other = self.f[clause][other_idx].unsigned_abs();

            // if no replacement, case on the other watched literal
            if !replaced {
                match self.dag[lit].value {
                    None => { // implied unit
                        self.dag[other].value = Some(self.f[clause][other_idx] > 0);
                        self.dag[other].dlevel = self.dlevel;
                        self.dag[other].clause = clause;
                    },
                    Some(false) => { // conflict
                        if !self.conflict(clause) { return false; }
                    }
                    _ => {} // clause is sat, no action necesssary
                }
            }
        }

        true
    }

    fn conflict(&mut self, clause: usize) -> bool {
        false
    }
}

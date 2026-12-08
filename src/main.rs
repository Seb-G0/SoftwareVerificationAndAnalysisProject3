use std::io::Read;

fn main() {
    // read file given as first command line arg or otherwise stdin
    let input = match std::env::args().nth(1) {
        Some(path) => std::fs::read_to_string(path).expect("could not read input file"),
        None => {
            let mut buf = String::new();
            std::io::stdin().read_to_string(&mut buf).expect("could not read stdin");
            buf
        }
    };
    let (formula, nvars) = parse(&input);

    // an empty clause can never be satisfied
    if formula.iter().any(|clause| clause.is_empty()) {
        println!("UNSAT");
        return;
    }

    let mut solver = Solver::new(&formula, nvars);
}

// parses a dimacs cnf string, returns the clauses and the number of variables
fn parse(input: &str) -> (Vec<Vec<isize>>, usize) {
    let mut formula = vec![];
    let mut clause = vec![];
    let mut nvars = 0;

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('c') { continue; }
        // satlib benchmarks end with a % line
        if line.starts_with('%') { break; }
        // header is p cnf <nvars> <nclauses>
        if line.starts_with('p') {
            nvars = line.split_whitespace().nth(2).expect("bad header").parse().expect("bad header");
            continue;
        }

        // clauses can span lines, 0 ends a clause
        for tok in line.split_whitespace() {
            let lit: isize = tok.parse().expect("bad literal");
            if lit == 0 {
                formula.push(clause);
                clause = vec![];
                continue;
            }
            nvars = nvars.max(lit.unsigned_abs());
            // skip duplicate literals
            if !clause.contains(&lit) { clause.push(lit); }
        }
    }
    // last clause may be missing its 0
    if !clause.is_empty() { formula.push(clause); }

    // drop tautologies, a clause with x and -x is always true
    formula.retain(|clause: &Vec<isize>| !clause.iter().any(|lit| clause.contains(&-lit)));

    (formula, nvars)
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
    assignments: Vec<usize>,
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
            assignments: vec![],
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
                self.assignments.push(lit);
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
            self.assignments.push(decision);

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
                        self.assignments.push(other);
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
        if self.dlevel == 0 { return false; } // no decision to undo
        let mut clause = self.f[clause].clone();

        let mut idx = self.assignments.len() - 1;
        while clause.iter().filter(|&&x| self.dag[x.unsigned_abs() as usize].dlevel == self.dlevel).count() > 1 {
            while !clause.contains(&(self.assignments[idx] as isize)) {
                idx -= 1;
            }

            let lit = self.assignments[idx];
            clause.swap_remove(clause.iter().position(|&x| x == lit as isize).unwrap());
            clause.append(&mut self.f[self.dag[lit].clause]);
            clause.dedup();
        }

        let mut i = 0;

        while i < clause.len() {
            if clause.contains(&(-1 * clause[i])) {
                clause.swap_remove(clause.iter().position(|&x| x == -1 * clause[i]).unwrap());
                clause.swap_remove(clause.iter().position(|&x| x == clause[i]).unwrap());
            } else {
                i += 1;
            }
        }

        clause.sort_by(|a, b| self.dag[b.unsigned_abs() as usize].dlevel.cmp(&self.dag[a.unsigned_abs() as usize].dlevel));
        self.f.push(clause.clone());
        let level2 = self.dag[clause[1].unsigned_abs() as usize].dlevel;
        for mut node in self.dag.iter_mut() {
            if node.dlevel > level2 {
                node.value = None;
            }
        }

        self.dlevel = level2+1;
        self.dag[clause[1].unsigned_abs() as usize].value = Some(clause[1] > 0);
        self.propagate(clause[1].unsigned_abs())
    }
}

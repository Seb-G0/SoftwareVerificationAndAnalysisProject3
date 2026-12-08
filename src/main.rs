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
    solver.solve();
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
    qhead: usize,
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
            qhead: 0,
            dlevel: 0,
            nclauses: formula.len(),
            nvars: nvars
        }
    }

    pub fn solve(&mut self) {
        // init watchlist, the first two entries of each clause are the watched literals
        for (idx, clause) in self.f.iter().enumerate() {
            if clause.len() <= 1 { continue; }
            self.watch[clause[0].unsigned_abs()].push(idx);
            self.watch[clause[1].unsigned_abs()].push(idx);
        }

        // handle unit clauses
        for idx in 0..self.f.len() {
            if self.f[idx].len() == 1 {
                match self.value(self.f[idx][0]) {
                    Some(false) => { println!("UNSAT"); return; }
                    None => self.assign(self.f[idx][0], idx),
                    _ => {}
                }
            }
        }

        loop {
            if let Some(clause) = self.propagate() {
                if self.dlevel == 0 { println!("UNSAT"); return; } // no decision to undo
                self.conflict(clause);
                continue;
            }

            let Some(decision) = (1..=self.nvars).find(|&var| self.dag[var].value == None) else {
                println!("SAT");
                for (lit, node) in self.dag.iter().enumerate().skip(1) {
                    println!("{}: {}", lit, node.value.unwrap());
                }
                return;
            };
            self.dlevel += 1;
            self.assign(-(decision as isize), usize::MAX);
        }
    }

    // value of a literal under the current assignment, accounts for negation
    fn value(&self, lit: isize) -> Option<bool> {
        self.dag[lit.unsigned_abs()].value.map(|v| v == (lit > 0))
    }

    // makes lit true, clause is the reason or usize::MAX for a decision
    fn assign(&mut self, lit: isize, clause: usize) {
        let var = lit.unsigned_abs();
        self.dag[var].value = Some(lit > 0);
        self.dag[var].dlevel = self.dlevel;
        self.dag[var].clause = clause;
        self.assignments.push(var);
    }

    // propagates every assignment not yet propagated, returns the conflicting clause if any
    fn propagate(&mut self) -> Option<usize> {
        while self.qhead < self.assignments.len() {
            let var = self.assignments[self.qhead];
            self.qhead += 1;

            let mut i = 0;
            while i < self.watch[var].len() {
                let clause = self.watch[var][i];
                // keep the watched literal of var at index 1
                if self.f[clause][0].unsigned_abs() == var { self.f[clause].swap(0, 1); }
                // watched literal is not false or other watched literal is true, nothing to do
                if self.value(self.f[clause][1]) != Some(false) || self.value(self.f[clause][0]) == Some(true) {
                    i += 1;
                    continue;
                }

                // look for a replacement
                let mut replaced = false;
                for replacement_idx in 2..self.f[clause].len() {
                    if self.value(self.f[clause][replacement_idx]) != Some(false) {
                        self.f[clause].swap(1, replacement_idx);
                        self.watch[self.f[clause][1].unsigned_abs()].push(clause);
                        self.watch[var].swap_remove(i);
                        replaced = true;
                        break;
                    }
                }
                if replaced { continue; }

                // if no replacement, case on the other watched literal
                match self.value(self.f[clause][0]) {
                    None => self.assign(self.f[clause][0], clause), // implied unit
                    _ => return Some(clause) // conflict
                }
                i += 1;
            }
        }
        None
    }

    // learns a 1-uip clause from the conflict and backjumps
    fn conflict(&mut self, clause: usize) {
        let mut learned = self.f[clause].clone();

        // while more than 1 literal with current decision level, resolve on the most recently assigned one
        let mut idx = self.assignments.len() - 1;
        while learned.iter().filter(|&&x| self.dag[x.unsigned_abs()].dlevel == self.dlevel).count() > 1 {
            while !learned.iter().any(|&x| x.unsigned_abs() == self.assignments[idx]) {
                idx -= 1;
            }
            let var = self.assignments[idx];
            let reason = self.dag[var].clause;
            learned.retain(|&x| x.unsigned_abs() != var);
            for &x in self.f[reason].iter() {
                if x.unsigned_abs() != var && !learned.contains(&x) { learned.push(x); }
            }
        }

        // uip literal first, 2nd highest decision level second
        learned.sort_by(|a, b| self.dag[b.unsigned_abs()].dlevel.cmp(&self.dag[a.unsigned_abs()].dlevel));
        let level2 = if learned.len() > 1 { self.dag[learned[1].unsigned_abs()].dlevel } else { 0 };

        // unset all assignments with greater decision level
        while let Some(&var) = self.assignments.last() {
            if self.dag[var].dlevel <= level2 { break; }
            self.dag[var].value = None;
            self.assignments.pop();
        }
        self.qhead = self.assignments.len();
        self.dlevel = level2;

        // add learned clause and set the uip literal
        let idx = self.f.len();
        if learned.len() > 1 {
            self.watch[learned[0].unsigned_abs()].push(idx);
            self.watch[learned[1].unsigned_abs()].push(idx);
        }
        self.f.push(learned.clone());
        self.assign(learned[0], idx);
    }
}

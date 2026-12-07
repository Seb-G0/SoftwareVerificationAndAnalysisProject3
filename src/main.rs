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
    clause: isize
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
                self.dag[lit].clause = idx as isize;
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
            self.dag[decision].clause = -1;
            self.decisions.push(decision);

            if !self.propagate(decision) {
                println!("UNSAT");
                return;
            }
        }
    }

    // lit is the literal to check, returns false if formula is determined to be unsat
    fn propagate(&mut self, lit: usize) -> bool {
        // TODO
        true
    }
}

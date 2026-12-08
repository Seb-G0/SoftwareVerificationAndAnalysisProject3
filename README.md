# CPSC 4540 Project 3

Andy Ma and Sebastian Gonzalez

## Build and Run Instructions

Ensure cargo is installed and then use `cargo build` or `cargo run`. The binary either takes a file as the first command line argument or reads from stdin.

## Extensions

We implemented CDCL (1-UIP clause learning with non-chronological backjumping) and 2 watched literals.

CDCL improves upon DPLL by intelligently choosing which decision literal to backtrack to upon conflict. Whereas DPLL just walks back up to the most recent decision literal that can be switched, CDCL analyzes the conflict clause to learn a new clause with only one literal decided by the most recent decision. It then jumps back to the second most recent decision in the new clause, whereupon the new clause is immediately unit.

2 watched literals improves upon the propagation step of DPLL. Normal DPLL must iterate over every occurrence of the changed literal to check for new units or conflicts. 2 watched literals uses the observation that as long as there are at least 2 non-false literals in a clause, it cannot be unit or conflicting. Thus, we can just pick two such literals to watch for each clause.

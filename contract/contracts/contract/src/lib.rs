#![no_std]

use soroban_sdk::{contract, contractimpl, Env, Symbol, Vec, Map};

// Data keys
const CANDIDATES: Symbol = Symbol::short("CANDS");
const VOTES: Symbol = Symbol::short("VOTES");

#[contract]
pub struct VotingContract;

#[contractimpl]
impl VotingContract {

    // Initialize candidates list
    pub fn init(env: Env, candidates: Vec<Symbol>) {
        let mut votes: Map<Symbol, u32> = Map::new(&env);

        for candidate in candidates.iter() {
            votes.set(candidate.clone(), 0);
        }

        env.storage().instance().set(&CANDIDATES, &candidates);
        env.storage().instance().set(&VOTES, &votes);
    }

    // Vote for a candidate
    pub fn vote(env: Env, candidate: Symbol) {
        let mut votes: Map<Symbol, u32> =
            env.storage().instance().get(&VOTES).unwrap();

        let count = votes.get(candidate.clone()).unwrap_or(0);
        votes.set(candidate, count + 1);

        env.storage().instance().set(&VOTES, &votes);
    }

    // Get vote count of a candidate
    pub fn get_votes(env: Env, candidate: Symbol) -> u32 {
        let votes: Map<Symbol, u32> =
            env.storage().instance().get(&VOTES).unwrap();

        votes.get(candidate).unwrap_or(0)
    }

    // Get all candidates
    pub fn get_candidates(env: Env) -> Vec<Symbol> {
        env.storage().instance().get(&CANDIDATES).unwrap()
    }
}
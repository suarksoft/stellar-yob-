#![no_std]
use soroban_sdk::{contract, contractimpl, Env, Symbol, String, Address};

#[contract]
pub struct ExpenseContract;

#[contractimpl]
impl ExpenseContract {
    pub fn initialize(env: Env) -> Symbol {
        Symbol::new(&env, "initialized")
    }
    
    pub fn create_group(env: Env, group_id: String, admin: Address) -> String {
        let key = Symbol::new(&env, "group");
        env.storage().instance().set(&key, &group_id);
        group_id
    }
    
    pub fn get_group(env: Env) -> String {
        let key = Symbol::new(&env, "group");
        env.storage()
            .instance()
            .get(&key)
            .unwrap_or_else(|| String::from_str(&env, "none"))
    }
}

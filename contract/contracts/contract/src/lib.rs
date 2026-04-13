#![no_std]
use soroban_sdk::{contract, contractimpl, Env, Address, Map, Symbol};

#[contract]
pub struct SmartWills;

#[contractimpl]
impl SmartWills {

    // Create a will
    pub fn create_will(
        env: Env,
        owner: Address,
        beneficiary: Address,
        amount: i128,
        unlock_time: u64
    ) {
        let key = Symbol::short("WILL");
        let mut wills: Map<Address, (Address, i128, u64)> =
            env.storage().instance().get(&key).unwrap_or(Map::new(&env));

        wills.set(owner.clone(), (beneficiary, amount, unlock_time));
        env.storage().instance().set(&key, &wills);
    }

    // Claim the will
    pub fn claim(env: Env, owner: Address, claimant: Address) {
        let key = Symbol::short("WILL");
        let mut wills: Map<Address, (Address, i128, u64)> =
            env.storage().instance().get(&key).unwrap();

        let (beneficiary, amount, unlock_time) = wills.get(owner.clone()).unwrap();

        // Ensure correct beneficiary
        if claimant != beneficiary {
            panic!("Not authorized");
        }

        // Ensure time condition
        let current_time = env.ledger().timestamp();
        if current_time < unlock_time {
            panic!("Too early to claim");
        }

        // Transfer logic (pseudo - depends on token integration)
        // token.transfer(owner, beneficiary, amount);

        // Remove will after claim
        wills.remove(owner);
        env.storage().instance().set(&key, &wills);
    }
}
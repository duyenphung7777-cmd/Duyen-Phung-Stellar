#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, symbol_short};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Ticket(Address), 
    Admin,
}

#[contract]
pub struct EventTickets;

#[contractimpl]
impl EventTickets {
    pub fn init(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("Already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    pub fn mint(env: Env, to: Address) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).expect("Not initialized");
        admin.require_auth();

        // FIX: We use .clone() here so 'to' isn't consumed 
        // before the .set() call below.
        if env.storage().persistent().has(&DataKey::Ticket(to.clone())) {
            panic!("User already has a ticket");
        }

        // FIX: Removed the underscore from Data_Key
        env.storage().persistent().set(&DataKey::Ticket(to), &true);
    }

    pub fn redeem(env: Env, user: Address) {
        user.require_auth();

        if !env.storage().persistent().has(&DataKey::Ticket(user.clone())) {
            panic!("No valid ticket found");
        }

        env.storage().persistent().remove(&DataKey::Ticket(user));
        
        env.events().publish((symbol_short!("ticket"), symbol_short!("used")), true);
    }

    pub fn has_ticket(env: Env, user: Address) -> bool {
        env.storage().persistent().has(&DataKey::Ticket(user))
    }
}
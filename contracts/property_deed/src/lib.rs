#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, Map, String};

#[contract]
pub struct PropertyDeed;

#[contractimpl]
impl PropertyDeed {
    /// Initialize the contract with the admin address
    pub fn init(env: Env, admin: Address) {
        if env.storage().instance().get::<_, bool>(&"initialized").is_some() {
            panic!("Already initialized");
        }
        env.storage().instance().set(&"initialized", &true);
        env.storage().instance().set(&"admin", &admin);
    }

    /// Admin registers a new property with an owner and location
    pub fn register_property(env: Env, property_id: u64, owner: Address, location: String) {
        let admin: Address = env.storage().instance().get(&"admin").unwrap();
        admin.require_auth();

        let mut properties: Map<u64, (Address, String)> = env
            .storage()
            .instance()
            .get(&"properties")
            .unwrap_or(Map::new(&env));

        if properties.contains_key(property_id) {
            panic!("Property already registered");
        }

        properties.set(property_id, (owner, location));
        env.storage().instance().set(&"properties", &properties);
    }

    /// Transfer deed to a new owner - only current owner can transfer
    pub fn transfer_deed(env: Env, property_id: u64, new_owner: Address) {
        let properties: Map<u64, (Address, String)> = env
            .storage()
            .instance()
            .get(&"properties")
            .unwrap_or(Map::new(&env));

        let (current_owner, location) = properties
            .get(property_id)
            .unwrap_or_else(|| panic!("Property not found"));

        current_owner.require_auth();

        let mut properties = properties;
        properties.set(property_id, (new_owner, location));
        env.storage().instance().set(&"properties", &properties);
    }

    /// Get property details: owner and location
    pub fn get_property(env: Env, property_id: u64) -> (Address, String) {
        let properties: Map<u64, (Address, String)> = env
            .storage()
            .instance()
            .get(&"properties")
            .unwrap_or(Map::new(&env));

        properties
            .get(property_id)
            .unwrap_or_else(|| panic!("Property not found"))
    }

    /// Get the current owner of a property
    pub fn get_owner(env: Env, property_id: u64) -> Address {
        let properties: Map<u64, (Address, String)> = env
            .storage()
            .instance()
            .get(&"properties")
            .unwrap_or(Map::new(&env));

        let (owner, _) = properties
            .get(property_id)
            .unwrap_or_else(|| panic!("Property not found"));

        owner
    }
}

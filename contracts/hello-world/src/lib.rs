#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Address, Symbol, String, symbol_short};

// Escrow structure to track marketplace transactions
#[contracttype]
#[derive(Clone)]
pub struct Escrow {
    pub escrow_id: u64,
    pub buyer: Address,
    pub seller: Address,
    pub amount: i128,
    pub is_completed: bool,
    pub is_released: bool,
    pub created_at: u64,
}

// Mapping escrow_id to Escrow details
#[contracttype]
pub enum EscrowBook {
    Escrow(u64)
}

// Counter for creating unique escrow IDs
const ESCROW_COUNT: Symbol = symbol_short!("ESC_CNT");

#[contract]
pub struct EscrowContract;

#[contractimpl]
impl EscrowContract {

    // Function 1: Create a new escrow transaction
    pub fn create_escrow(
        env: Env,
        buyer: Address,
        seller: Address,
        amount: i128
    ) -> u64 {
        // Require buyer authentication
        buyer.require_auth();

        // Get and increment escrow counter
        let mut escrow_count: u64 = env.storage().instance().get(&ESCROW_COUNT).unwrap_or(0);
        escrow_count += 1;

        let timestamp = env.ledger().timestamp();

        // Create new escrow record
        let escrow = Escrow {
            escrow_id: escrow_count,
            buyer: buyer.clone(),
            seller: seller.clone(),
            amount,
            is_completed: false,
            is_released: false,
            created_at: timestamp,
        };

        // Store escrow data
        env.storage().instance().set(&EscrowBook::Escrow(escrow_count), &escrow);
        env.storage().instance().set(&ESCROW_COUNT, &escrow_count);
        
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Escrow Created - ID: {}, Amount: {}", escrow_count, amount);

        escrow_count
    }

    // Function 2: Release payment to seller (called by buyer after receiving goods)
    pub fn release_payment(env: Env, escrow_id: u64) {
        let mut escrow = Self::view_escrow(env.clone(), escrow_id);

        // Verify escrow exists and is not already released
        if escrow.escrow_id == 0 {
            log!(&env, "Escrow not found!");
            panic!("Escrow not found!");
        }

        // Require buyer authentication
        escrow.buyer.require_auth();

        if escrow.is_released {
            log!(&env, "Payment already released!");
            panic!("Payment already released!");
        }

        // Mark as completed and released
        escrow.is_completed = true;
        escrow.is_released = true;

        // Update escrow record
        env.storage().instance().set(&EscrowBook::Escrow(escrow_id), &escrow);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Payment Released - Escrow ID: {}, Amount: {} to Seller", escrow_id, escrow.amount);
    }

    // Function 3: Refund payment to buyer (in case of dispute or cancellation)
    pub fn refund_payment(env: Env, escrow_id: u64) {
        let mut escrow = Self::view_escrow(env.clone(), escrow_id);

        // Verify escrow exists
        if escrow.escrow_id == 0 {
            log!(&env, "Escrow not found!");
            panic!("Escrow not found!");
        }

        // Require seller authentication (seller initiates refund)
        escrow.seller.require_auth();

        if escrow.is_released {
            log!(&env, "Payment already processed!");
            panic!("Payment already processed!");
        }

        // Mark as completed (but not released to seller)
        escrow.is_completed = true;

        // Update escrow record
        env.storage().instance().set(&EscrowBook::Escrow(escrow_id), &escrow);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Payment Refunded - Escrow ID: {}, Amount: {} to Buyer", escrow_id, escrow.amount);
    }

    // Function 4: View escrow details
    pub fn view_escrow(env: Env, escrow_id: u64) -> Escrow {
        let key = EscrowBook::Escrow(escrow_id);
        
        env.storage().instance().get(&key).unwrap_or(Escrow {
            escrow_id: 0,
            buyer: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            seller: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            amount: 0,
            is_completed: false,
            is_released: false,
            created_at: 0,
        })
    }
}
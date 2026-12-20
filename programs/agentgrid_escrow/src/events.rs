use anchor_lang::prelude::*;

#[event]
pub struct ConfigUpdated {
    pub admin: Pubkey,
    pub checker: Pubkey,
    pub fee_receiver: Pubkey,
    pub mint: Pubkey,
    pub min_verdict_window: i64,
}

#[event]
pub struct JobCreated {
    pub job: Pubkey,
    pub buyer: Pubkey,
    pub job_id: u64,
    pub price: u64,
    pub deposit: u64,
    pub spec_hash: [u8; 32],
    pub tests_hash: [u8; 32],
    pub checker: Pubkey,
    pub fee_receiver: Pubkey,
    pub mint: Pubkey,
}

#[event]
pub struct JobAwarded {
    pub job: Pubkey,
    pub seller: Pubkey,
}

#[event]
pub struct JobAccepted {
    pub job: Pubkey,
    pub seller: Pubkey,
    pub deliver_by: i64,
}

#[event]
pub struct JobCancelled {
    pub job: Pubkey,
}

#[event]
pub struct JobDelivered {
    pub job: Pubkey,
    pub delivery_hash: [u8; 32],
    pub verdict_by: i64,
}

#[event]
pub struct VerdictPosted {
    pub job: Pubkey,
    pub passed: bool,
    pub tests_hash: [u8; 32],
    pub log_hash: [u8; 32],
}

#[event]
pub struct JobExpired {
    pub job: Pubkey,
    pub no_delivery: bool,
}

#[event]
pub struct Claimed {
    pub job: Pubkey,
    pub claimer: Pubkey,
    pub amount: u64,
    pub vault_closed: bool,
}

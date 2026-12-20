use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub admin: Pubkey,
    pub checker: Pubkey,
    pub fee_receiver: Pubkey,
    pub mint: Pubkey,
    pub min_verdict_window: i64,
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug, InitSpace)]
pub enum JobState {
    Open,
    Awarded,
    Accepted,
    Delivered,
    Cancelled,
    Passed,
    Failed,
    ExpiredNoDelivery,
    ExpiredNoVerdict,
}

impl JobState {
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            JobState::Cancelled
                | JobState::Passed
                | JobState::Failed
                | JobState::ExpiredNoDelivery
                | JobState::ExpiredNoVerdict
        )
    }
}

#[account]
#[derive(InitSpace)]
pub struct Job {
    pub buyer: Pubkey,
    pub seller: Pubkey,
    pub mint: Pubkey,
    pub job_id: u64,
    pub price: u64,
    pub deposit: u64,
    pub spec_hash: [u8; 32],
    pub tests_hash: [u8; 32],
    pub delivery_hash: [u8; 32],
    pub log_hash: [u8; 32],
    pub checker: Pubkey,
    pub fee_receiver: Pubkey,
    pub deliver_window: i64,
    pub verdict_window: i64,
    pub created_at: i64,
    pub accepted_at: i64,
    pub delivered_at: i64,
    pub settled_at: i64,
    pub deliver_by: i64,
    pub verdict_by: i64,
    pub state: JobState,
    pub buyer_owed: u64,
    pub seller_owed: u64,
    pub fee_owed: u64,
    pub bump: u8,
    pub vault_bump: u8,
}

impl Job {
    pub fn total_owed(&self) -> Result<u64> {
        self.buyer_owed
            .checked_add(self.seller_owed)
            .and_then(|s| s.checked_add(self.fee_owed))
            .ok_or_else(|| error!(crate::error::EscrowError::Overflow))
    }
}

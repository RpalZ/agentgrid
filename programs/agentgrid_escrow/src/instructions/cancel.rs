use anchor_lang::prelude::*;
use anchor_spl::token_interface::TokenAccount;

use crate::{
    constants::*,
    error::EscrowError,
    events::JobCancelled,
    payout::{settle, Exit},
    state::{Job, JobState},
};

#[derive(Accounts)]
pub struct Cancel<'info> {
    pub buyer: Signer<'info>,
    #[account(
        mut,
        has_one = buyer @ EscrowError::NotBuyer,
        constraint = matches!(job.state, JobState::Open | JobState::Awarded) @ EscrowError::InvalidState,
    )]
    pub job: Box<Account<'info, Job>>,
    #[account(seeds = [VAULT_SEED, job.key().as_ref()], bump = job.vault_bump)]
    pub vault: Box<InterfaceAccount<'info, TokenAccount>>,
}

pub fn handle_cancel(ctx: Context<Cancel>) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    let balance = ctx.accounts.vault.amount;
    let job = &mut ctx.accounts.job;
    settle(job, Exit::Cancel, balance, now)?;
    emit!(JobCancelled { job: job.key() });
    Ok(())
}

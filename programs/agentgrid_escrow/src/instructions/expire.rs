use anchor_lang::prelude::*;
use anchor_spl::token_interface::TokenAccount;

use crate::{
    constants::*,
    error::EscrowError,
    events::JobExpired,
    payout::{settle, Exit},
    state::{Job, JobState},
};

/// Anyone may call the expire instructions once a deadline has passed, so no
/// job can stay locked (invariant I5).
#[derive(Accounts)]
pub struct Expire<'info> {
    #[account(mut)]
    pub job: Box<Account<'info, Job>>,
    #[account(seeds = [VAULT_SEED, job.key().as_ref()], bump = job.vault_bump)]
    pub vault: Box<InterfaceAccount<'info, TokenAccount>>,
}

pub fn handle_expire_delivery(ctx: Context<Expire>) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    let balance = ctx.accounts.vault.amount;
    let job = &mut ctx.accounts.job;
    require!(job.state == JobState::Accepted, EscrowError::InvalidState);
    require!(now > job.deliver_by, EscrowError::DeadlineNotReached);
    settle(job, Exit::ExpireNoDelivery, balance, now)?;
    emit!(JobExpired {
        job: job.key(),
        no_delivery: true,
    });
    Ok(())
}

pub fn handle_expire_verdict(ctx: Context<Expire>) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    let balance = ctx.accounts.vault.amount;
    let job = &mut ctx.accounts.job;
    require!(job.state == JobState::Delivered, EscrowError::InvalidState);
    require!(now > job.verdict_by, EscrowError::DeadlineNotReached);
    settle(job, Exit::ExpireNoVerdict, balance, now)?;
    emit!(JobExpired {
        job: job.key(),
        no_delivery: false,
    });
    Ok(())
}

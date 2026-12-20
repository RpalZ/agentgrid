use anchor_lang::prelude::*;
use anchor_spl::token_interface::TokenAccount;

use crate::{
    constants::*,
    error::EscrowError,
    events::VerdictPosted,
    payout::{settle, Exit},
    state::{Job, JobState},
};

#[derive(Accounts)]
pub struct PostVerdict<'info> {
    pub checker: Signer<'info>,
    #[account(
        mut,
        has_one = checker @ EscrowError::NotChecker,
        constraint = job.state == JobState::Delivered @ EscrowError::InvalidState,
    )]
    pub job: Box<Account<'info, Job>>,
    #[account(seeds = [VAULT_SEED, job.key().as_ref()], bump = job.vault_bump)]
    pub vault: Box<InterfaceAccount<'info, TokenAccount>>,
}

/// The checker chooses only between the two payouts of system-design §3; the
/// verdict itself is trusted to the checker (system-design §1).
pub fn handle_post_verdict(
    ctx: Context<PostVerdict>,
    passed: bool,
    log_hash: [u8; 32],
) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    let balance = ctx.accounts.vault.amount;
    let job = &mut ctx.accounts.job;
    require!(now <= job.verdict_by, EscrowError::DeadlinePassed);
    require!(log_hash != ZERO_HASH, EscrowError::ZeroHash);
    job.log_hash = log_hash;
    settle(
        job,
        if passed { Exit::Pass } else { Exit::Fail },
        balance,
        now,
    )?;
    emit!(VerdictPosted {
        job: job.key(),
        passed,
        tests_hash: job.tests_hash,
        log_hash,
    });
    Ok(())
}

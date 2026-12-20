use anchor_lang::prelude::*;

use crate::{
    constants::*,
    error::EscrowError,
    events::JobDelivered,
    state::{Job, JobState},
};

#[derive(Accounts)]
pub struct Deliver<'info> {
    pub seller: Signer<'info>,
    #[account(
        mut,
        has_one = seller @ EscrowError::NotSeller,
        constraint = job.state == JobState::Accepted @ EscrowError::InvalidState,
    )]
    pub job: Box<Account<'info, Job>>,
}

pub fn handle_deliver(ctx: Context<Deliver>, delivery_hash: [u8; 32]) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    let job = &mut ctx.accounts.job;
    require!(now <= job.deliver_by, EscrowError::DeadlinePassed);
    require!(delivery_hash != ZERO_HASH, EscrowError::ZeroHash);
    job.delivery_hash = delivery_hash;
    job.delivered_at = now;
    job.verdict_by = now
        .checked_add(job.verdict_window)
        .ok_or(EscrowError::Overflow)?;
    job.state = JobState::Delivered;
    emit!(JobDelivered {
        job: job.key(),
        delivery_hash,
        verdict_by: job.verdict_by,
    });
    Ok(())
}

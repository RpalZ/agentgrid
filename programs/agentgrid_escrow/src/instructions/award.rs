use anchor_lang::prelude::*;

use crate::{
    error::EscrowError,
    events::JobAwarded,
    state::{Job, JobState},
};

#[derive(Accounts)]
pub struct Award<'info> {
    pub buyer: Signer<'info>,
    #[account(
        mut,
        has_one = buyer @ EscrowError::NotBuyer,
        constraint = job.state == JobState::Open @ EscrowError::InvalidState,
    )]
    pub job: Box<Account<'info, Job>>,
}

pub fn handle_award(ctx: Context<Award>, seller: Pubkey) -> Result<()> {
    let job = &mut ctx.accounts.job;
    for other in [job.buyer, job.checker, job.fee_receiver, Pubkey::default()] {
        require_keys_neq!(seller, other, EscrowError::RolesNotDistinct);
    }
    job.seller = seller;
    job.state = JobState::Awarded;
    emit!(JobAwarded {
        job: job.key(),
        seller,
    });
    Ok(())
}

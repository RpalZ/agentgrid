use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};

use crate::{
    constants::*,
    error::EscrowError,
    events::JobAccepted,
    state::{Job, JobState},
    vault,
};

#[derive(Accounts)]
pub struct Accept<'info> {
    pub seller: Signer<'info>,
    #[account(
        mut,
        has_one = seller @ EscrowError::NotSeller,
        constraint = job.state == JobState::Awarded @ EscrowError::InvalidState,
    )]
    pub job: Box<Account<'info, Job>>,
    #[account(
        address = job.mint @ EscrowError::WrongMint,
        constraint = *mint.to_account_info().owner == token_program.key() @ EscrowError::WrongTokenProgram,
    )]
    pub mint: Box<InterfaceAccount<'info, Mint>>,
    #[account(mut, seeds = [VAULT_SEED, job.key().as_ref()], bump = job.vault_bump)]
    pub vault: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = seller,
        token::token_program = token_program,
    )]
    pub seller_token: Box<InterfaceAccount<'info, TokenAccount>>,
    pub token_program: Interface<'info, TokenInterface>,
}

pub fn handle_accept(ctx: Context<Accept>) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    let deposit = ctx.accounts.job.deposit;
    vault::deposit(
        &ctx.accounts.token_program,
        &ctx.accounts.mint,
        &ctx.accounts.seller_token,
        &ctx.accounts.seller,
        &mut ctx.accounts.vault,
        deposit,
    )?;
    let job = &mut ctx.accounts.job;
    job.accepted_at = now;
    job.deliver_by = now
        .checked_add(job.deliver_window)
        .ok_or(EscrowError::Overflow)?;
    job.state = JobState::Accepted;
    emit!(JobAccepted {
        job: job.key(),
        seller: job.seller,
        deliver_by: job.deliver_by,
    });
    Ok(())
}

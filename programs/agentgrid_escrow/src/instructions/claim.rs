use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};

use crate::{
    constants::*,
    error::EscrowError,
    events::Claimed,
    state::Job,
    vault::{self, JobSigner},
};

#[derive(Accounts)]
pub struct Claim<'info> {
    pub claimer: Signer<'info>,
    #[account(
        mut,
        constraint = job.state.is_terminal() @ EscrowError::InvalidState,
    )]
    pub job: Box<Account<'info, Job>>,
    #[account(
        address = job.mint @ EscrowError::WrongMint,
        constraint = *mint.to_account_info().owner == token_program.key() @ EscrowError::WrongTokenProgram,
    )]
    pub mint: Box<InterfaceAccount<'info, Mint>>,
    #[account(mut, seeds = [VAULT_SEED, job.key().as_ref()], bump = job.vault_bump)]
    pub vault: Box<InterfaceAccount<'info, TokenAccount>>,
    /// Any token account of the payment mint; the claimer chooses where its own share goes.
    #[account(
        mut,
        token::mint = mint,
        token::token_program = token_program,
        constraint = destination.key() != vault.key() @ EscrowError::DestinationIsVault,
    )]
    pub destination: Box<InterfaceAccount<'info, TokenAccount>>,
    /// CHECK: only receives the vault's rent when the vault closes; address pinned to the job's buyer.
    #[account(mut, address = job.buyer @ EscrowError::NotBuyer)]
    pub buyer: UncheckedAccount<'info>,
    pub token_program: Interface<'info, TokenInterface>,
}

pub fn handle_claim(ctx: Context<Claim>) -> Result<()> {
    let claimer = ctx.accounts.claimer.key();
    let balance = ctx.accounts.vault.amount;
    let job = &mut ctx.accounts.job;

    let total_owed = job.total_owed()?;
    let amount = if claimer == job.buyer {
        // The buyer also takes any surplus that arrived after settlement.
        let surplus = balance
            .checked_sub(total_owed)
            .ok_or(EscrowError::VaultShortfall)?;
        let amount = job
            .buyer_owed
            .checked_add(surplus)
            .ok_or(EscrowError::Overflow)?;
        job.buyer_owed = 0;
        amount
    } else if claimer == job.seller {
        std::mem::take(&mut job.seller_owed)
    } else if claimer == job.fee_receiver {
        std::mem::take(&mut job.fee_owed)
    } else {
        return err!(EscrowError::NotAParty);
    };
    require!(amount > 0, EscrowError::NothingToClaim);

    let signer = JobSigner {
        buyer: job.buyer,
        job_id: job.job_id.to_le_bytes(),
        bump: [job.bump],
    };
    let job_key = job.key();
    let all_claimed = job.total_owed()? == 0;
    let job_info = ctx.accounts.job.to_account_info();

    vault::withdraw(
        &ctx.accounts.token_program,
        &ctx.accounts.mint,
        &ctx.accounts.vault,
        job_info.clone(),
        &signer,
        &ctx.accounts.destination,
        amount,
    )?;

    ctx.accounts.vault.reload()?;
    let vault_closed = all_claimed && ctx.accounts.vault.amount == 0;
    if vault_closed {
        vault::close(
            &ctx.accounts.token_program,
            &ctx.accounts.vault,
            job_info,
            &signer,
            ctx.accounts.buyer.to_account_info(),
        )?;
    }

    emit!(Claimed {
        job: job_key,
        claimer,
        amount,
        vault_closed,
    });
    Ok(())
}

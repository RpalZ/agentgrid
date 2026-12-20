//! Token moves in and out of a job's vault.

use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    self, CloseAccount, Mint, TokenAccount, TokenInterface, TransferChecked,
};

use crate::{constants::JOB_SEED, error::EscrowError};

/// Moves `amount` from a party into the vault and requires the vault balance to
/// rise by exactly that amount (invariant I10).
pub fn deposit<'info>(
    token_program: &Interface<'info, TokenInterface>,
    mint: &InterfaceAccount<'info, Mint>,
    from: &InterfaceAccount<'info, TokenAccount>,
    authority: &Signer<'info>,
    vault: &mut InterfaceAccount<'info, TokenAccount>,
    amount: u64,
) -> Result<()> {
    if amount == 0 {
        return Ok(());
    }
    let before = vault.amount;
    token_interface::transfer_checked(
        CpiContext::new(
            token_program.key(),
            TransferChecked {
                from: from.to_account_info(),
                mint: mint.to_account_info(),
                to: vault.to_account_info(),
                authority: authority.to_account_info(),
            },
        ),
        amount,
        mint.decimals,
    )?;
    vault.reload()?;
    let increase = vault
        .amount
        .checked_sub(before)
        .ok_or(EscrowError::TransferShortfall)?;
    require_eq!(increase, amount, EscrowError::TransferShortfall);
    Ok(())
}

/// Signer seeds of the Job PDA, which owns the vault.
pub struct JobSigner {
    pub buyer: Pubkey,
    pub job_id: [u8; 8],
    pub bump: [u8; 1],
}

impl JobSigner {
    pub fn seeds(&self) -> [&[u8]; 4] {
        [JOB_SEED, self.buyer.as_ref(), &self.job_id, &self.bump]
    }
}

#[allow(clippy::too_many_arguments)]
pub fn withdraw<'info>(
    token_program: &Interface<'info, TokenInterface>,
    mint: &InterfaceAccount<'info, Mint>,
    vault: &InterfaceAccount<'info, TokenAccount>,
    job: AccountInfo<'info>,
    signer: &JobSigner,
    to: &InterfaceAccount<'info, TokenAccount>,
    amount: u64,
) -> Result<()> {
    let seeds = signer.seeds();
    let signer_seeds: &[&[&[u8]]] = &[&seeds];
    token_interface::transfer_checked(
        CpiContext::new_with_signer(
            token_program.key(),
            TransferChecked {
                from: vault.to_account_info(),
                mint: mint.to_account_info(),
                to: to.to_account_info(),
                authority: job,
            },
            signer_seeds,
        ),
        amount,
        mint.decimals,
    )
}

pub fn close<'info>(
    token_program: &Interface<'info, TokenInterface>,
    vault: &InterfaceAccount<'info, TokenAccount>,
    job: AccountInfo<'info>,
    signer: &JobSigner,
    rent_to: AccountInfo<'info>,
) -> Result<()> {
    let seeds = signer.seeds();
    let signer_seeds: &[&[&[u8]]] = &[&seeds];
    token_interface::close_account(CpiContext::new_with_signer(
        token_program.key(),
        CloseAccount {
            account: vault.to_account_info(),
            destination: rent_to,
            authority: job,
        },
        signer_seeds,
    ))
}

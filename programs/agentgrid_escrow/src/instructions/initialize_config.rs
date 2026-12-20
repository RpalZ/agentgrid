use anchor_lang::prelude::*;
use anchor_spl::token_interface::Mint;

use crate::{
    constants::*, error::EscrowError, events::ConfigUpdated, program::AgentgridEscrow,
    state::Config,
};

#[derive(Accounts)]
pub struct InitializeConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        init,
        payer = admin,
        space = 8 + Config::INIT_SPACE,
        seeds = [CONFIG_SEED],
        bump
    )]
    pub config: Box<Account<'info, Config>>,
    #[account(
        constraint = mint.freeze_authority.is_none() @ EscrowError::MintHasFreezeAuthority,
        constraint = mint.to_account_info().data_len() == BASE_MINT_LEN @ EscrowError::MintHasExtensions,
    )]
    pub mint: Box<InterfaceAccount<'info, Mint>>,
    #[account(
        constraint = program.programdata_address()? == Some(program_data.key()) @ EscrowError::NotUpgradeAuthority
    )]
    pub program: Program<'info, AgentgridEscrow>,
    #[account(
        constraint = program_data.upgrade_authority_address == Some(admin.key()) @ EscrowError::NotUpgradeAuthority
    )]
    pub program_data: Account<'info, ProgramData>,
    pub system_program: Program<'info, System>,
}

pub fn handle_initialize_config(
    ctx: Context<InitializeConfig>,
    checker: Pubkey,
    fee_receiver: Pubkey,
    min_verdict_window: i64,
) -> Result<()> {
    validate_config(checker, fee_receiver, min_verdict_window)?;
    let config = &mut ctx.accounts.config;
    config.admin = ctx.accounts.admin.key();
    config.checker = checker;
    config.fee_receiver = fee_receiver;
    config.mint = ctx.accounts.mint.key();
    config.min_verdict_window = min_verdict_window;
    config.bump = ctx.bumps.config;
    emit!(ConfigUpdated {
        admin: config.admin,
        checker,
        fee_receiver,
        mint: config.mint,
        min_verdict_window,
    });
    Ok(())
}

pub fn validate_config(
    checker: Pubkey,
    fee_receiver: Pubkey,
    min_verdict_window: i64,
) -> Result<()> {
    require_keys_neq!(checker, fee_receiver, EscrowError::RolesNotDistinct);
    require_keys_neq!(checker, Pubkey::default(), EscrowError::RolesNotDistinct);
    require_keys_neq!(
        fee_receiver,
        Pubkey::default(),
        EscrowError::RolesNotDistinct
    );
    require!(
        (MIN_WINDOW..=MAX_WINDOW).contains(&min_verdict_window),
        EscrowError::InvalidWindow
    );
    Ok(())
}

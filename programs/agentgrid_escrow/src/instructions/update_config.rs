use anchor_lang::prelude::*;

use crate::{
    constants::*, error::EscrowError, events::ConfigUpdated,
    instructions::initialize_config::validate_config, state::Config,
};

#[derive(Accounts)]
pub struct UpdateConfig<'info> {
    pub admin: Signer<'info>,
    #[account(
        mut,
        seeds = [CONFIG_SEED],
        bump = config.bump,
        has_one = admin @ EscrowError::NotAdmin,
    )]
    pub config: Box<Account<'info, Config>>,
}

/// Changes apply to new jobs only; running jobs keep the checker and fee
/// receiver they were created with. The mint is fixed.
pub fn handle_update_config(
    ctx: Context<UpdateConfig>,
    new_admin: Pubkey,
    checker: Pubkey,
    fee_receiver: Pubkey,
    min_verdict_window: i64,
) -> Result<()> {
    validate_config(checker, fee_receiver, min_verdict_window)?;
    require_keys_neq!(new_admin, Pubkey::default(), EscrowError::NotAdmin);
    let config = &mut ctx.accounts.config;
    config.admin = new_admin;
    config.checker = checker;
    config.fee_receiver = fee_receiver;
    config.min_verdict_window = min_verdict_window;
    emit!(ConfigUpdated {
        admin: new_admin,
        checker,
        fee_receiver,
        mint: config.mint,
        min_verdict_window,
    });
    Ok(())
}

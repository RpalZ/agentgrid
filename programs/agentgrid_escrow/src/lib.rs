//! AgentGrid escrow: holds a buyer's payment and a seller's deposit for one
//! coding job and releases them only along the paths in docs/system-design.md.

pub mod constants;
pub mod error;
pub mod events;
pub mod instructions;
pub mod payout;
pub mod state;
pub mod vault;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("4n5A72V2ee3KvQJ1jj42qEEPEJakLNi6vh5uow7XUva7");

#[program]
pub mod agentgrid_escrow {
    use super::*;

    pub fn initialize_config(
        ctx: Context<InitializeConfig>,
        checker: Pubkey,
        fee_receiver: Pubkey,
        min_verdict_window: i64,
    ) -> Result<()> {
        instructions::initialize_config::handle_initialize_config(
            ctx,
            checker,
            fee_receiver,
            min_verdict_window,
        )
    }

    pub fn update_config(
        ctx: Context<UpdateConfig>,
        new_admin: Pubkey,
        checker: Pubkey,
        fee_receiver: Pubkey,
        min_verdict_window: i64,
    ) -> Result<()> {
        instructions::update_config::handle_update_config(
            ctx,
            new_admin,
            checker,
            fee_receiver,
            min_verdict_window,
        )
    }

    pub fn create_job(ctx: Context<CreateJob>, args: CreateJobArgs) -> Result<()> {
        instructions::create_job::handle_create_job(ctx, args)
    }

    pub fn award(ctx: Context<Award>, seller: Pubkey) -> Result<()> {
        instructions::award::handle_award(ctx, seller)
    }

    pub fn accept(ctx: Context<Accept>) -> Result<()> {
        instructions::accept::handle_accept(ctx)
    }

    pub fn cancel(ctx: Context<Cancel>) -> Result<()> {
        instructions::cancel::handle_cancel(ctx)
    }

    pub fn deliver(ctx: Context<Deliver>, delivery_hash: [u8; 32]) -> Result<()> {
        instructions::deliver::handle_deliver(ctx, delivery_hash)
    }

    pub fn post_verdict(ctx: Context<PostVerdict>, passed: bool, log_hash: [u8; 32]) -> Result<()> {
        instructions::post_verdict::handle_post_verdict(ctx, passed, log_hash)
    }

    pub fn expire_delivery(ctx: Context<Expire>) -> Result<()> {
        instructions::expire::handle_expire_delivery(ctx)
    }

    pub fn expire_verdict(ctx: Context<Expire>) -> Result<()> {
        instructions::expire::handle_expire_verdict(ctx)
    }

    pub fn claim(ctx: Context<Claim>) -> Result<()> {
        instructions::claim::handle_claim(ctx)
    }
}

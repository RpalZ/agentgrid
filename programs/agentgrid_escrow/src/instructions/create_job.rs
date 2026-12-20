use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};

use crate::{
    constants::*,
    error::EscrowError,
    events::JobCreated,
    state::{Config, Job, JobState},
    vault,
};

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug)]
pub struct CreateJobArgs {
    pub job_id: u64,
    pub price: u64,
    pub deposit: u64,
    pub spec_hash: [u8; 32],
    pub tests_hash: [u8; 32],
    pub deliver_window: i64,
    pub verdict_window: i64,
    pub expected_checker: Pubkey,
    pub expected_fee_receiver: Pubkey,
}

#[derive(Accounts)]
#[instruction(args: CreateJobArgs)]
pub struct CreateJob<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Box<Account<'info, Config>>,
    #[account(
        address = config.mint @ EscrowError::WrongMint,
        constraint = *mint.to_account_info().owner == token_program.key() @ EscrowError::WrongTokenProgram,
    )]
    pub mint: Box<InterfaceAccount<'info, Mint>>,
    #[account(
        init,
        payer = buyer,
        space = 8 + Job::INIT_SPACE,
        seeds = [JOB_SEED, buyer.key().as_ref(), &args.job_id.to_le_bytes()],
        bump
    )]
    pub job: Box<Account<'info, Job>>,
    #[account(
        init,
        payer = buyer,
        seeds = [VAULT_SEED, job.key().as_ref()],
        bump,
        token::mint = mint,
        token::authority = job,
        token::token_program = token_program,
    )]
    pub vault: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = buyer,
        token::token_program = token_program,
    )]
    pub buyer_token: Box<InterfaceAccount<'info, TokenAccount>>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

pub fn handle_create_job(ctx: Context<CreateJob>, args: CreateJobArgs) -> Result<()> {
    let config = &ctx.accounts.config;
    let buyer = ctx.accounts.buyer.key();

    require!(args.price > 0, EscrowError::ZeroPrice);
    args.price
        .checked_add(args.deposit)
        .ok_or(EscrowError::Overflow)?;
    require!(args.spec_hash != ZERO_HASH, EscrowError::ZeroHash);
    require!(args.tests_hash != ZERO_HASH, EscrowError::ZeroHash);
    require_keys_eq!(
        args.expected_checker,
        config.checker,
        EscrowError::ConfigMismatch
    );
    require_keys_eq!(
        args.expected_fee_receiver,
        config.fee_receiver,
        EscrowError::ConfigMismatch
    );
    require_keys_neq!(buyer, config.checker, EscrowError::RolesNotDistinct);
    require_keys_neq!(buyer, config.fee_receiver, EscrowError::RolesNotDistinct);

    let max_deliver = if args.deposit == 0 {
        MAX_DELIVER_WINDOW_NO_DEPOSIT
    } else {
        MAX_WINDOW
    };
    require!(
        (MIN_WINDOW..=max_deliver).contains(&args.deliver_window),
        EscrowError::InvalidWindow
    );
    require!(
        (config.min_verdict_window..=MAX_WINDOW).contains(&args.verdict_window),
        EscrowError::InvalidWindow
    );

    let now = Clock::get()?.unix_timestamp;
    let job_key = ctx.accounts.job.key();
    let job = &mut ctx.accounts.job;
    job.buyer = buyer;
    job.seller = Pubkey::default();
    job.mint = ctx.accounts.mint.key();
    job.job_id = args.job_id;
    job.price = args.price;
    job.deposit = args.deposit;
    job.spec_hash = args.spec_hash;
    job.tests_hash = args.tests_hash;
    job.delivery_hash = ZERO_HASH;
    job.log_hash = ZERO_HASH;
    job.checker = config.checker;
    job.fee_receiver = config.fee_receiver;
    job.deliver_window = args.deliver_window;
    job.verdict_window = args.verdict_window;
    job.created_at = now;
    job.state = JobState::Open;
    job.bump = ctx.bumps.job;
    job.vault_bump = ctx.bumps.vault;

    vault::deposit(
        &ctx.accounts.token_program,
        &ctx.accounts.mint,
        &ctx.accounts.buyer_token,
        &ctx.accounts.buyer,
        &mut ctx.accounts.vault,
        args.price,
    )?;

    emit!(JobCreated {
        job: job_key,
        buyer,
        job_id: args.job_id,
        price: args.price,
        deposit: args.deposit,
        spec_hash: args.spec_hash,
        tests_hash: args.tests_hash,
        checker: config.checker,
        fee_receiver: config.fee_receiver,
        mint: config.mint,
    });
    Ok(())
}

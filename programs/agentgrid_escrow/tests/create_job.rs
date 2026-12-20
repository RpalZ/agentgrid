//! S1.2: create_job (system-design §2 Job, §5, §6).

mod common;

use {
    agentgrid_escrow::{
        error::EscrowError, JobState, MAX_DELIVER_WINDOW_NO_DEPOSIT, MAX_WINDOW, MIN_WINDOW,
    },
    anchor_lang::prelude::Pubkey,
    anchor_spl::token_2022::spl_token_2022::state::AccountState,
    common::*,
    solana_signer::Signer,
};

#[test]
fn create_job_locks_the_price_and_records_the_terms() {
    let mut env = Env::new();
    let buyer_ata = env.ata(&env.buyer.pubkey());
    let job = env.open_job(7);

    assert_eq!(env.balance(&vault_pda(&job)), PRICE);
    assert_eq!(env.balance(&buyer_ata), START_BALANCE - PRICE);

    let j = env.job(&job);
    assert_eq!(j.buyer, env.buyer.pubkey());
    assert_eq!(j.seller, Pubkey::default());
    assert_eq!(j.mint, env.mint);
    assert_eq!(j.job_id, 7);
    assert_eq!((j.price, j.deposit), (PRICE, DEPOSIT));
    assert_eq!((j.spec_hash, j.tests_hash), (SPEC_HASH, TESTS_HASH));
    assert_eq!(j.delivery_hash, [0u8; 32]);
    assert_eq!(j.checker, env.checker.pubkey());
    assert_eq!(j.fee_receiver, env.fee_receiver.pubkey());
    assert_eq!(
        (j.deliver_window, j.verdict_window),
        (DELIVER_WINDOW, VERDICT_WINDOW)
    );
    assert_eq!(j.created_at, T0);
    assert_eq!(j.state, JobState::Open);
    assert_eq!((j.buyer_owed, j.seller_owed, j.fee_owed), (0, 0, 0));
}

#[test]
fn zero_price_is_rejected() {
    let mut env = Env::new();
    let mut args = env.args(1);
    args.price = 0;
    assert_err(env.create_job_with(args), EscrowError::ZeroPrice);
}

#[test]
fn price_plus_deposit_must_not_overflow() {
    let mut env = Env::new();
    let mut args = env.args(1);
    args.price = u64::MAX;
    args.deposit = 1;
    assert_err(env.create_job_with(args), EscrowError::Overflow);
}

#[test]
fn zero_hashes_are_rejected() {
    let mut env = Env::new();
    let mut args = env.args(1);
    args.spec_hash = [0u8; 32];
    assert_err(env.create_job_with(args), EscrowError::ZeroHash);
    let mut args = env.args(1);
    args.tests_hash = [0u8; 32];
    assert_err(env.create_job_with(args), EscrowError::ZeroHash);
}

#[test]
fn buyer_must_confirm_the_current_checker_and_fee_receiver() {
    let mut env = Env::new();
    let mut args = env.args(1);
    args.expected_checker = Pubkey::new_unique();
    assert_err(env.create_job_with(args), EscrowError::ConfigMismatch);
    let mut args = env.args(1);
    args.expected_fee_receiver = Pubkey::new_unique();
    assert_err(env.create_job_with(args), EscrowError::ConfigMismatch);
}

#[test]
fn admin_rotation_in_flight_makes_create_fail_instead_of_binding_new_terms() {
    let mut env = Env::new();
    let args = env.args(1); // the buyer signed against the current checker
    let admin = env.admin.insecure_clone();
    let fee = env.fee_receiver.pubkey();
    assert_ok(env.update_config(
        &admin,
        admin.pubkey(),
        Pubkey::new_unique(),
        fee,
        MIN_VERDICT_WINDOW,
    ));
    assert_err(env.create_job_with(args), EscrowError::ConfigMismatch);
}

#[test]
fn buyer_cannot_be_checker_or_fee_receiver() {
    let mut env = Env::new();
    for who in [
        env.checker.insecure_clone(),
        env.fee_receiver.insecure_clone(),
    ] {
        let owner = who.pubkey();
        let ata = env.ata(&owner);
        env.set_token_account(ata, owner, START_BALANCE, AccountState::Initialized);
        let args = env.args(1);
        let mint = env.mint;
        assert_err(
            env.create_job_as(&who, args, mint),
            EscrowError::RolesNotDistinct,
        );
    }
}

#[test]
fn only_the_configured_mint_is_accepted() {
    let mut env = Env::new();
    let (real, other) = (env.mint, Pubkey::new_unique());
    env.set_mint(other, None);
    env.mint = other; // give the buyer a funded account of the other mint
    let owner = env.buyer.pubkey();
    let ata = env.ata(&owner);
    env.set_token_account(ata, owner, START_BALANCE, AccountState::Initialized);
    env.mint = real;
    let buyer = env.buyer.insecure_clone();
    let args = env.args(1);
    assert_err(
        env.create_job_as(&buyer, args, other),
        EscrowError::WrongMint,
    );
}

#[test]
fn deliver_window_bounds() {
    for (deposit, window) in [
        (DEPOSIT, MIN_WINDOW - 1),
        (DEPOSIT, MAX_WINDOW + 1),
        (0, MAX_DELIVER_WINDOW_NO_DEPOSIT + 1),
    ] {
        let mut env = Env::new();
        let mut args = env.args(1);
        args.deposit = deposit;
        args.deliver_window = window;
        assert_err(env.create_job_with(args), EscrowError::InvalidWindow);
    }
    // The edges themselves are allowed.
    for (id, deposit, window) in [
        (1, DEPOSIT, MIN_WINDOW),
        (2, DEPOSIT, MAX_WINDOW),
        (3, 0, MAX_DELIVER_WINDOW_NO_DEPOSIT),
    ] {
        let mut env = Env::new();
        let mut args = env.args(id);
        args.deposit = deposit;
        args.deliver_window = window;
        assert_ok(env.create_job_with(args));
    }
}

#[test]
fn verdict_window_must_respect_the_config_minimum() {
    let mut env = Env::new();
    let mut args = env.args(1);
    args.verdict_window = MIN_VERDICT_WINDOW - 1;
    assert_err(env.create_job_with(args), EscrowError::InvalidWindow);
    let mut args = env.args(1);
    args.verdict_window = MAX_WINDOW + 1;
    assert_err(env.create_job_with(args), EscrowError::InvalidWindow);
    let mut args = env.args(1);
    args.verdict_window = MIN_VERDICT_WINDOW;
    assert_ok(env.create_job_with(args));
}

#[test]
fn a_job_id_cannot_be_reused() {
    let mut env = Env::new();
    env.open_job(1);
    let args = env.args(1);
    assert_fails(env.create_job_with(args));
}

#[test]
fn prefunded_job_and_vault_addresses_do_not_block_creation() {
    let mut env = Env::new();
    let job = job_pda(&env.buyer.pubkey(), 1);
    env.svm.airdrop(&job, 1_000_000).unwrap();
    env.svm.airdrop(&vault_pda(&job), 1_000_000).unwrap();
    env.open_job(1);
    assert_eq!(env.balance(&vault_pda(&job)), PRICE);
}

#[test]
fn buyer_without_enough_tokens_cannot_create() {
    let mut env = Env::new();
    let mut args = env.args(1);
    args.price = START_BALANCE + 1;
    assert_fails(env.create_job_with(args));
}

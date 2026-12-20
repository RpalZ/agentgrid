//! S1.8: claim, pull settlement (system-design §3, §5, I1, I2, I5).

mod common;

use {
    agentgrid_escrow::{error::EscrowError, JobState},
    anchor_lang::prelude::Pubkey,
    anchor_spl::token_2022::spl_token_2022::state::AccountState,
    common::*,
    solana_signer::Signer,
};

fn passed_job(env: &mut Env, id: u64) -> Pubkey {
    let job = env.delivered_job(id);
    let checker = env.checker.insecure_clone();
    assert_ok(env.verdict_as(&checker, job, true, LOG_HASH));
    job
}

fn failed_job(env: &mut Env, id: u64) -> Pubkey {
    let job = env.delivered_job(id);
    let checker = env.checker.insecure_clone();
    assert_ok(env.verdict_as(&checker, job, false, LOG_HASH));
    job
}

#[test]
fn seller_claims_a_passed_job_and_the_vault_closes_with_rent_to_the_buyer() {
    let mut env = Env::new();
    let job = passed_job(&mut env, 1);
    let vault = vault_pda(&job);
    let vault_rent = env.lamports(&vault);
    let buyer_lamports = env.lamports(&env.buyer.pubkey());

    let seller = env.seller.insecure_clone();
    assert_ok(env.claim(&seller, job));

    assert_eq!(
        env.balance(&env.ata(&seller.pubkey())),
        START_BALANCE + PRICE
    );
    assert!(!env.exists(&vault), "vault closed after the last claim");
    assert_eq!(
        env.lamports(&env.buyer.pubkey()),
        buyer_lamports + vault_rent
    );
    let j = env.job(&job);
    assert_eq!((j.buyer_owed, j.seller_owed, j.fee_owed), (0, 0, 0));
    assert_eq!(
        j.state,
        JobState::Passed,
        "the job account stays as the record"
    );
}

#[test]
fn a_failed_job_needs_two_claims_and_closes_on_the_second() {
    let mut env = Env::new();
    let job = failed_job(&mut env, 1);
    let vault = vault_pda(&job);
    let (buyer, fee) = (
        env.buyer.insecure_clone(),
        env.fee_receiver.insecure_clone(),
    );

    assert_ok(env.claim(&fee, job));
    assert!(env.exists(&vault), "buyer has not claimed yet");
    assert_eq!(env.balance(&env.ata(&fee.pubkey())), DEPOSIT);

    assert_ok(env.claim(&buyer, job));
    assert!(!env.exists(&vault));
    assert_eq!(env.balance(&env.ata(&buyer.pubkey())), START_BALANCE);
}

#[test]
fn claim_needs_a_terminal_state() {
    let mut env = Env::new();
    let job = env.delivered_job(1);
    let seller = env.seller.insecure_clone();
    assert_err(env.claim(&seller, job), EscrowError::InvalidState);
}

#[test]
fn outsiders_and_the_checker_cannot_claim() {
    let mut env = Env::new();
    let job = failed_job(&mut env, 1);
    let (outsider, checker) = (env.outsider.insecure_clone(), env.checker.insecure_clone());
    assert_err(env.claim(&outsider, job), EscrowError::NotAParty);
    let dest = Pubkey::new_unique();
    env.set_token_account(dest, checker.pubkey(), 0, AccountState::Initialized);
    assert_err(env.claim_to(&checker, job, dest), EscrowError::NotAParty);
}

#[test]
fn each_share_is_claimed_once_and_empty_shares_are_refused() {
    let mut env = Env::new();
    let job = failed_job(&mut env, 1);
    let (buyer, seller) = (env.buyer.insecure_clone(), env.seller.insecure_clone());
    assert_err(env.claim(&seller, job), EscrowError::NothingToClaim);
    assert_ok(env.claim(&buyer, job));
    assert_err(env.claim(&buyer, job), EscrowError::NothingToClaim);
}

#[test]
fn claimer_may_send_its_share_to_any_account_of_the_mint() {
    let mut env = Env::new();
    let job = passed_job(&mut env, 1);
    let seller = env.seller.insecure_clone();
    let cold_wallet = Pubkey::new_unique();
    let dest = Pubkey::new_unique();
    env.set_token_account(dest, cold_wallet, 0, AccountState::Initialized);
    assert_ok(env.claim_to(&seller, job, dest));
    assert_eq!(env.balance(&dest), PRICE + DEPOSIT);
}

#[test]
fn destination_of_another_mint_is_rejected() {
    let mut env = Env::new();
    let job = passed_job(&mut env, 1);
    let seller = env.seller.insecure_clone();
    let real = env.mint;
    let other = Pubkey::new_unique();
    env.set_mint(other, None);
    env.mint = other;
    let dest = Pubkey::new_unique();
    env.set_token_account(dest, seller.pubkey(), 0, AccountState::Initialized);
    env.mint = real;
    assert_fails(env.claim_to(&seller, job, dest));
}

#[test]
fn rent_account_must_be_the_jobs_buyer() {
    use {
        agentgrid_escrow::{accounts as acc, instruction as ix},
        anchor_lang::{solana_program::instruction::Instruction, InstructionData, ToAccountMetas},
    };
    let mut env = Env::new();
    let job = passed_job(&mut env, 1);
    let seller = env.seller.insecure_clone();
    let instruction = Instruction::new_with_bytes(
        program_id(),
        &ix::Claim {}.data(),
        acc::Claim {
            claimer: seller.pubkey(),
            job,
            mint: env.mint,
            vault: vault_pda(&job),
            destination: env.ata(&seller.pubkey()),
            buyer: seller.pubkey(), // tries to take the vault's rent
            token_program: env.token_program,
        }
        .to_account_metas(None),
    );
    assert_err(env.send(instruction, &[&seller]), EscrowError::NotBuyer);
}

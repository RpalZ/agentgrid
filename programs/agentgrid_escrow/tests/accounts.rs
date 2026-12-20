//! S1.10 follow-ups from the security pass: account substitution, the token
//! program check, and claiming into the vault (escrow-security items 3, 4, 6).

mod common;

use {
    agentgrid_escrow::{accounts as acc, error::EscrowError, instruction as ix},
    anchor_lang::{
        prelude::Pubkey, solana_program::instruction::Instruction, InstructionData, ToAccountMetas,
    },
    anchor_spl::{token::spl_token, token_2022::spl_token_2022},
    common::*,
    solana_signer::Signer,
};

const CONSTRAINT_SEEDS: u32 = 2006;

/// Two jobs from the same buyer: A is the target, B has a richer vault.
fn two_jobs(env: &mut Env, a_state: fn(&mut Env, u64) -> Pubkey) -> (Pubkey, Pubkey) {
    let a = a_state(env, 1);
    let mut args = env.args(2);
    args.price = PRICE * 3;
    assert_ok(env.create_job_with(args));
    (a, job_pda(&env.buyer.pubkey(), 2))
}

#[test]
fn another_jobs_vault_is_rejected_everywhere() {
    // cancel
    let mut env = Env::new();
    let (a, b) = two_jobs(&mut env, Env::open_job);
    let buyer = env.buyer.insecure_clone();
    let i = Instruction::new_with_bytes(
        program_id(),
        &ix::Cancel {}.data(),
        acc::Cancel {
            buyer: buyer.pubkey(),
            job: a,
            vault: vault_pda(&b),
        }
        .to_account_metas(None),
    );
    assert_anchor_err(env.send(i, &[&buyer]), CONSTRAINT_SEEDS);

    // post_verdict
    let mut env = Env::new();
    let (a, b) = two_jobs(&mut env, Env::delivered_job);
    let checker = env.checker.insecure_clone();
    let i = Instruction::new_with_bytes(
        program_id(),
        &ix::PostVerdict {
            passed: true,
            log_hash: LOG_HASH,
        }
        .data(),
        acc::PostVerdict {
            checker: checker.pubkey(),
            job: a,
            vault: vault_pda(&b),
        }
        .to_account_metas(None),
    );
    assert_anchor_err(env.send(i, &[&checker]), CONSTRAINT_SEEDS);

    // expire_delivery and expire_verdict
    let mut env = Env::new();
    let (a, b) = two_jobs(&mut env, Env::accepted_job);
    env.set_time(T0 + 100 * DELIVER_WINDOW);
    let outsider = env.outsider.insecure_clone();
    for data in [ix::ExpireDelivery {}.data(), ix::ExpireVerdict {}.data()] {
        let i = Instruction::new_with_bytes(
            program_id(),
            &data,
            acc::Expire {
                job: a,
                vault: vault_pda(&b),
            }
            .to_account_metas(None),
        );
        assert_anchor_err(env.send(i, &[&outsider]), CONSTRAINT_SEEDS);
    }

    // claim
    let mut env = Env::new();
    let (a, b) = two_jobs(&mut env, Env::delivered_job);
    let (checker, seller) = (env.checker.insecure_clone(), env.seller.insecure_clone());
    assert_ok(env.verdict_as(&checker, a, true, LOG_HASH));
    let i = Instruction::new_with_bytes(
        program_id(),
        &ix::Claim {}.data(),
        acc::Claim {
            claimer: seller.pubkey(),
            job: a,
            mint: env.mint,
            vault: vault_pda(&b),
            destination: env.ata(&seller.pubkey()),
            buyer: env.buyer.pubkey(),
            token_program: env.token_program,
        }
        .to_account_metas(None),
    );
    assert_anchor_err(env.send(i, &[&seller]), CONSTRAINT_SEEDS);
    assert_eq!(env.balance(&vault_pda(&b)), PRICE * 3);
}

/// A token account at the party's ATA address for the (wrong) env.token_program,
/// so the instruction gets past account loading and reaches the program's check.
fn give_account(env: &mut Env, who: &str) {
    let owner = if who == "buyer" {
        env.buyer.pubkey()
    } else {
        env.seller.pubkey()
    };
    let ata = env.ata(&owner);
    env.set_token_account(
        ata,
        owner,
        START_BALANCE,
        anchor_spl::token_2022::spl_token_2022::state::AccountState::Initialized,
    );
}

#[test]
fn the_wrong_token_program_is_rejected() {
    for (mint_program, wrong) in [
        (spl_token::ID, spl_token_2022::ID),
        (spl_token_2022::ID, spl_token::ID),
    ] {
        // create_job
        let mut env = Env::with_token_program(mint_program);
        env.token_program = wrong;
        give_account(&mut env, "buyer");
        let args = env.args(1);
        // Anchor creates the vault (an `init` account) before it runs the mint
        // check, so the wrong token program is refused there (IncorrectProgramId).
        assert_fails(env.create_job_with(args));
        assert!(!env.exists(&job_pda(&env.buyer.pubkey(), 1)));

        // accept
        let mut env = Env::with_token_program(mint_program);
        let job = env.awarded_job(1);
        env.token_program = wrong;
        give_account(&mut env, "seller");
        let seller = env.seller.insecure_clone();
        assert_err(env.accept_as(&seller, job), EscrowError::WrongTokenProgram);

        // claim
        let mut env = Env::with_token_program(mint_program);
        let job = env.delivered_job(1);
        let (checker, seller) = (env.checker.insecure_clone(), env.seller.insecure_clone());
        assert_ok(env.verdict_as(&checker, job, true, LOG_HASH));
        env.token_program = wrong;
        give_account(&mut env, "seller");
        let dest = env.ata(&seller.pubkey());
        assert_err(
            env.claim_to(&seller, job, dest),
            EscrowError::WrongTokenProgram,
        );
    }
}

#[test]
fn a_claim_cannot_be_paid_into_the_vault() {
    let mut env = Env::new();
    let job = env.delivered_job(1);
    let (checker, seller) = (env.checker.insecure_clone(), env.seller.insecure_clone());
    assert_ok(env.verdict_as(&checker, job, true, LOG_HASH));
    // Anchor 1.x already rejects the vault passed twice as a writable account
    // (2040, duplicate mutable account); DestinationIsVault is a second guard.
    assert_anchor_err(env.claim_to(&seller, job, vault_pda(&job)), 2040);
    let j = env.job(&job);
    assert_eq!(
        j.seller_owed,
        PRICE + DEPOSIT,
        "nothing was taken from the seller's share"
    );
    assert_eq!(env.balance(&vault_pda(&job)), PRICE + DEPOSIT);
}

#[test]
fn a_party_that_never_claims_only_keeps_its_own_share_waiting() {
    let mut env = Env::new();
    let job = env.delivered_job(1);
    let (checker, buyer) = (env.checker.insecure_clone(), env.buyer.insecure_clone());
    assert_ok(env.verdict_as(&checker, job, false, LOG_HASH));
    assert_ok(env.claim(&buyer, job)); // the fee receiver never claims
    assert_eq!(env.balance(&env.ata(&buyer.pubkey())), START_BALANCE);
    assert!(
        env.exists(&vault_pda(&job)),
        "the vault waits for the fee receiver"
    );
    assert_eq!(env.balance(&vault_pda(&job)), DEPOSIT);
    let _ = Pubkey::default();
}

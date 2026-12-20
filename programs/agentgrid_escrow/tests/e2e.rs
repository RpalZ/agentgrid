//! S1.9: every row of system-design §3's table end to end, plus the attack
//! tests of §8 and a Token-2022 run.

mod common;

use {
    anchor_lang::prelude::Pubkey,
    anchor_spl::token_2022::{spl_token_2022, spl_token_2022::state::AccountState},
    common::*,
    solana_signer::Signer,
};

#[derive(Clone, Copy, Debug)]
enum Path {
    Cancel,
    Pass,
    Fail,
    ExpireNoDelivery,
    ExpireNoVerdict,
}

/// Runs a job to the terminal state of `path`.
fn run(env: &mut Env, path: Path, id: u64) -> Pubkey {
    let (buyer, checker, outsider) = (
        env.buyer.insecure_clone(),
        env.checker.insecure_clone(),
        env.outsider.insecure_clone(),
    );
    match path {
        Path::Cancel => {
            let job = env.awarded_job(id);
            assert_ok(env.cancel_as(&buyer, job));
            job
        }
        Path::Pass | Path::Fail => {
            let job = env.delivered_job(id);
            assert_ok(env.verdict_as(&checker, job, matches!(path, Path::Pass), LOG_HASH));
            job
        }
        Path::ExpireNoDelivery => {
            let job = env.accepted_job(id);
            env.set_time(T0 + DELIVER_WINDOW + 1);
            assert_ok(env.expire_delivery_as(&outsider, job));
            job
        }
        Path::ExpireNoVerdict => {
            let job = env.delivered_job(id);
            env.set_time(T0 + VERDICT_WINDOW + 1);
            assert_ok(env.expire_verdict_as(&outsider, job));
            job
        }
    }
}

/// Every party with something owed claims it; returns (buyer, seller, fee) balances.
fn claim_all(env: &mut Env, job: Pubkey) -> (u64, u64, u64) {
    let j = env.job(&job);
    let parties = [
        (env.buyer.insecure_clone(), j.buyer_owed),
        (env.seller.insecure_clone(), j.seller_owed),
        (env.fee_receiver.insecure_clone(), j.fee_owed),
    ];
    let vault = vault_pda(&job);
    let vault_balance = env.balance(&vault);
    assert_eq!(
        j.buyer_owed + j.seller_owed + j.fee_owed,
        vault_balance,
        "I1: owed amounts equal the vault balance at settlement"
    );
    for (who, owed) in parties {
        if owed > 0 {
            assert_ok(env.claim(&who, job));
        }
    }
    assert!(
        !env.exists(&vault),
        "vault closed once everything is claimed"
    );
    (
        env.balance(&env.ata(&env.buyer.pubkey())),
        env.balance(&env.ata(&env.seller.pubkey())),
        env.balance(&env.ata(&env.fee_receiver.pubkey())),
    )
}

fn expected(path: Path) -> (u64, u64, u64) {
    let s = START_BALANCE;
    match path {
        Path::Cancel => (s, s, 0),
        Path::Pass => (s - PRICE, s + PRICE, 0),
        Path::Fail | Path::ExpireNoDelivery => (s, s - DEPOSIT, DEPOSIT),
        Path::ExpireNoVerdict => (s, s, 0),
    }
}

const PATHS: [Path; 5] = [
    Path::Cancel,
    Path::Pass,
    Path::Fail,
    Path::ExpireNoDelivery,
    Path::ExpireNoVerdict,
];

#[test]
fn every_exit_pays_the_right_parties() {
    for path in PATHS {
        let mut env = Env::new();
        let job = run(&mut env, path, 1);
        assert_eq!(claim_all(&mut env, job), expected(path), "{path:?}");
    }
}

#[test]
fn every_exit_works_with_a_token_2022_mint() {
    for path in PATHS {
        let mut env = Env::with_token_program(spl_token_2022::ID);
        let job = run(&mut env, path, 1);
        assert_eq!(
            claim_all(&mut env, job),
            expected(path),
            "{path:?} on Token-2022"
        );
    }
}

#[test]
fn many_jobs_from_one_buyer_stay_separate() {
    let mut env = Env::new();
    let a = run(&mut env, Path::Pass, 1);
    let b = run(&mut env, Path::Fail, 2);
    assert_ne!(vault_pda(&a), vault_pda(&b));
    let (buyer, seller, fee) = (
        env.buyer.insecure_clone(),
        env.seller.insecure_clone(),
        env.fee_receiver.insecure_clone(),
    );
    assert_ok(env.claim(&seller, a));
    assert_ok(env.claim(&buyer, b));
    assert_ok(env.claim(&fee, b));
    let s = START_BALANCE;
    assert_eq!(env.balance(&env.ata(&buyer.pubkey())), s - PRICE);
    assert_eq!(env.balance(&env.ata(&seller.pubkey())), s + PRICE - DEPOSIT);
    assert_eq!(env.balance(&env.ata(&fee.pubkey())), DEPOSIT);
}

// ---------- attacks (system-design §8) ----------

#[test]
fn a_stranger_donating_to_the_vault_cannot_block_any_exit() {
    for path in PATHS {
        let mut env = Env::new();
        // Donate while the job is still running, before the terminal step.
        let job = match path {
            Path::Cancel => env.awarded_job(1),
            Path::Pass | Path::Fail | Path::ExpireNoVerdict => env.delivered_job(1),
            Path::ExpireNoDelivery => env.accepted_job(1),
        };
        env.donate(vault_pda(&job), 777);
        let (buyer, checker, outsider) = (
            env.buyer.insecure_clone(),
            env.checker.insecure_clone(),
            env.outsider.insecure_clone(),
        );
        match path {
            Path::Cancel => assert_ok(env.cancel_as(&buyer, job)),
            Path::Pass => assert_ok(env.verdict_as(&checker, job, true, LOG_HASH)),
            Path::Fail => assert_ok(env.verdict_as(&checker, job, false, LOG_HASH)),
            Path::ExpireNoDelivery => {
                env.set_time(T0 + DELIVER_WINDOW + 1);
                assert_ok(env.expire_delivery_as(&outsider, job));
            }
            Path::ExpireNoVerdict => {
                env.set_time(T0 + VERDICT_WINDOW + 1);
                assert_ok(env.expire_verdict_as(&outsider, job));
            }
        }
        let (b, s, f) = expected(path);
        assert_eq!(
            claim_all(&mut env, job),
            (b + 777, s, f),
            "{path:?}: surplus goes to the buyer"
        );
    }
}

#[test]
fn a_donation_before_accept_does_not_break_the_deposit_check() {
    let mut env = Env::new();
    let job = env.awarded_job(1);
    env.donate(vault_pda(&job), 5);
    let seller = env.seller.insecure_clone();
    assert_ok(env.accept_as(&seller, job));
    assert_eq!(env.balance(&vault_pda(&job)), PRICE + 5 + DEPOSIT);
}

#[test]
fn a_donation_after_settlement_goes_to_the_buyer_and_the_vault_still_closes() {
    let mut env = Env::new();
    let job = run(&mut env, Path::Fail, 1);
    let (buyer, fee) = (
        env.buyer.insecure_clone(),
        env.fee_receiver.insecure_clone(),
    );
    assert_ok(env.claim(&buyer, job));
    env.donate(vault_pda(&job), 300);
    assert_ok(env.claim(&fee, job));
    assert!(
        env.exists(&vault_pda(&job)),
        "surplus still waiting for the buyer"
    );
    assert_ok(env.claim(&buyer, job));
    assert!(!env.exists(&vault_pda(&job)));
    assert_eq!(env.balance(&env.ata(&buyer.pubkey())), START_BALANCE + 300);
    assert_eq!(env.balance(&env.ata(&fee.pubkey())), DEPOSIT);
}

#[test]
fn seller_closing_its_own_account_cannot_block_the_verdict() {
    let mut env = Env::new();
    let job = env.delivered_job(1);
    let seller = env.seller.insecure_clone();
    let seller_ata = env.ata(&seller.pubkey());
    let left = env.balance(&seller_ata);
    env.remove_account(seller_ata);

    let checker = env.checker.insecure_clone();
    assert_ok(env.verdict_as(&checker, job, true, LOG_HASH));
    let fresh = Pubkey::new_unique();
    env.set_token_account(fresh, seller.pubkey(), 0, AccountState::Initialized);
    assert_ok(env.claim_to(&seller, job, fresh));
    assert_eq!(env.balance(&fresh), PRICE + DEPOSIT);
    assert!(left > 0);
}

#[test]
fn buyer_freezing_or_handing_away_its_account_cannot_block_an_exit() {
    for frozen in [true, false] {
        let mut env = Env::new();
        let job = env.delivered_job(1);
        let buyer = env.buyer.insecure_clone();
        let buyer_ata = env.ata(&buyer.pubkey());
        let balance = env.balance(&buyer_ata);
        if frozen {
            env.set_token_account(buyer_ata, buyer.pubkey(), balance, AccountState::Frozen);
        } else {
            env.set_token_account(
                buyer_ata,
                Pubkey::new_unique(),
                balance,
                AccountState::Initialized,
            );
        }
        // Both exits that pay the buyer still go through.
        let outsider = env.outsider.insecure_clone();
        env.set_time(T0 + VERDICT_WINDOW + 1);
        assert_ok(env.expire_verdict_as(&outsider, job));
        let seller = env.seller.insecure_clone();
        assert_ok(env.claim(&seller, job));
        let fresh = Pubkey::new_unique();
        env.set_token_account(fresh, buyer.pubkey(), 0, AccountState::Initialized);
        assert_ok(env.claim_to(&buyer, job, fresh));
        assert_eq!(env.balance(&fresh), PRICE);
        assert!(!env.exists(&vault_pda(&job)));
    }
}

#[test]
fn a_missing_fee_receiver_account_only_delays_the_fee_share() {
    let mut env = Env::new();
    let fee = env.fee_receiver.insecure_clone();
    env.remove_account(env.ata(&fee.pubkey()));
    let job = run(&mut env, Path::Fail, 1);
    let buyer = env.buyer.insecure_clone();
    assert_ok(env.claim(&buyer, job));
    assert_eq!(env.balance(&env.ata(&buyer.pubkey())), START_BALANCE);
    let fresh = Pubkey::new_unique();
    env.set_token_account(fresh, fee.pubkey(), 0, AccountState::Initialized);
    assert_ok(env.claim_to(&fee, job, fresh));
    assert_eq!(env.balance(&fresh), DEPOSIT);
    assert!(!env.exists(&vault_pda(&job)));
}

//! S1.3-S1.7: award, cancel, accept, deliver, post_verdict, expire (system-design §3, §5).

mod common;

use {
    agentgrid_escrow::{error::EscrowError, JobState},
    common::*,
    solana_signer::Signer,
};

// ---------- award ----------

#[test]
fn buyer_awards_a_seller() {
    let mut env = Env::new();
    let job = env.awarded_job(1);
    let j = env.job(&job);
    assert_eq!(j.seller, env.seller.pubkey());
    assert_eq!(j.state, JobState::Awarded);
}

#[test]
fn only_the_buyer_can_award() {
    let mut env = Env::new();
    let job = env.open_job(1);
    let (outsider, seller) = (env.outsider.insecure_clone(), env.seller.pubkey());
    assert_err(env.award_as(&outsider, job, seller), EscrowError::NotBuyer);
}

#[test]
fn seller_must_be_a_fourth_distinct_key() {
    let mut env = Env::new();
    let job = env.open_job(1);
    let buyer = env.buyer.insecure_clone();
    for seller in [
        env.buyer.pubkey(),
        env.checker.pubkey(),
        env.fee_receiver.pubkey(),
        anchor_lang::prelude::Pubkey::default(),
    ] {
        assert_err(
            env.award_as(&buyer, job, seller),
            EscrowError::RolesNotDistinct,
        );
    }
}

#[test]
fn a_job_is_awarded_only_once() {
    let mut env = Env::new();
    let job = env.awarded_job(1);
    let (buyer, other) = (env.buyer.insecure_clone(), env.outsider.pubkey());
    assert_err(env.award_as(&buyer, job, other), EscrowError::InvalidState);
}

// ---------- cancel ----------

#[test]
fn buyer_cancels_an_open_or_awarded_job_and_is_owed_the_price() {
    let mut env = Env::new();
    let open = env.open_job(1);
    let awarded = env.awarded_job(2);
    let buyer = env.buyer.insecure_clone();
    for job in [open, awarded] {
        assert_ok(env.cancel_as(&buyer, job));
        let j = env.job(&job);
        assert_eq!(j.state, JobState::Cancelled);
        assert_eq!((j.buyer_owed, j.seller_owed, j.fee_owed), (PRICE, 0, 0));
        assert_eq!(j.settled_at, T0);
    }
}

#[test]
fn only_the_buyer_can_cancel() {
    let mut env = Env::new();
    let job = env.open_job(1);
    let seller = env.seller.insecure_clone();
    assert_err(env.cancel_as(&seller, job), EscrowError::NotBuyer);
}

#[test]
fn cancel_is_closed_once_the_seller_has_accepted() {
    let mut env = Env::new();
    let buyer = env.buyer.insecure_clone();
    let accepted = env.accepted_job(1);
    assert_err(env.cancel_as(&buyer, accepted), EscrowError::InvalidState);
    let delivered = env.delivered_job(2);
    assert_err(env.cancel_as(&buyer, delivered), EscrowError::InvalidState);
}

// ---------- accept ----------

#[test]
fn seller_accepts_by_locking_the_deposit() {
    let mut env = Env::new();
    let seller_ata = env.ata(&env.seller.pubkey());
    let job = env.accepted_job(1);
    assert_eq!(env.balance(&vault_pda(&job)), PRICE + DEPOSIT);
    assert_eq!(env.balance(&seller_ata), START_BALANCE - DEPOSIT);
    let j = env.job(&job);
    assert_eq!(j.state, JobState::Accepted);
    assert_eq!(j.accepted_at, T0);
    assert_eq!(j.deliver_by, T0 + DELIVER_WINDOW);
}

#[test]
fn only_the_awarded_seller_can_accept() {
    let mut env = Env::new();
    let job = env.awarded_job(1);
    let outsider = env.outsider.insecure_clone();
    assert_err(env.accept_as(&outsider, job), EscrowError::NotSeller);
}

#[test]
fn accept_needs_an_awarded_job() {
    let mut env = Env::new();
    let open = env.open_job(1);
    let seller = env.seller.insecure_clone();
    // On an open job the seller is not yet set, so the seller check fails first.
    assert_err(env.accept_as(&seller, open), EscrowError::NotSeller);
    let accepted = env.accepted_job(2);
    assert_err(env.accept_as(&seller, accepted), EscrowError::InvalidState);
}

#[test]
fn deliver_window_starts_at_accept_not_at_creation() {
    let mut env = Env::new();
    let job = env.awarded_job(1);
    env.set_time(T0 + 5_000);
    let seller = env.seller.insecure_clone();
    assert_ok(env.accept_as(&seller, job));
    assert_eq!(env.job(&job).deliver_by, T0 + 5_000 + DELIVER_WINDOW);
}

#[test]
fn zero_deposit_job_runs_without_locking_anything_from_the_seller() {
    let mut env = Env::new();
    let mut args = env.args(1);
    args.deposit = 0;
    args.deliver_window = 3_600;
    assert_ok(env.create_job_with(args));
    let job = job_pda(&env.buyer.pubkey(), 1);
    let (buyer, seller) = (env.buyer.insecure_clone(), env.seller.insecure_clone());
    let seller_key = seller.pubkey();
    assert_ok(env.award_as(&buyer, job, seller_key));
    assert_ok(env.accept_as(&seller, job));
    assert_eq!(env.balance(&vault_pda(&job)), PRICE);
    assert_eq!(env.balance(&env.ata(&seller_key)), START_BALANCE);
}

// ---------- deliver ----------

#[test]
fn seller_delivers_a_hash_before_the_deadline() {
    let mut env = Env::new();
    let job = env.accepted_job(1);
    env.set_time(T0 + DELIVER_WINDOW); // exactly at the deadline is still in time
    let seller = env.seller.insecure_clone();
    assert_ok(env.deliver_as(&seller, job, DELIVERY_HASH));
    let j = env.job(&job);
    assert_eq!(j.state, JobState::Delivered);
    assert_eq!(j.delivery_hash, DELIVERY_HASH);
    assert_eq!(j.delivered_at, T0 + DELIVER_WINDOW);
    assert_eq!(j.verdict_by, T0 + DELIVER_WINDOW + VERDICT_WINDOW);
}

#[test]
fn delivery_after_the_deadline_is_rejected() {
    let mut env = Env::new();
    let job = env.accepted_job(1);
    env.set_time(T0 + DELIVER_WINDOW + 1);
    let seller = env.seller.insecure_clone();
    assert_err(
        env.deliver_as(&seller, job, DELIVERY_HASH),
        EscrowError::DeadlinePassed,
    );
}

#[test]
fn deliver_checks_signer_hash_and_state() {
    let mut env = Env::new();
    let job = env.accepted_job(1);
    let (buyer, seller) = (env.buyer.insecure_clone(), env.seller.insecure_clone());
    assert_err(
        env.deliver_as(&buyer, job, DELIVERY_HASH),
        EscrowError::NotSeller,
    );
    assert_err(
        env.deliver_as(&seller, job, [0u8; 32]),
        EscrowError::ZeroHash,
    );
    assert_ok(env.deliver_as(&seller, job, DELIVERY_HASH));
    assert_err(
        env.deliver_as(&seller, job, [9u8; 32]),
        EscrowError::InvalidState,
    );
}

// ---------- post_verdict ----------

#[test]
fn checker_passes_a_delivered_job() {
    let mut env = Env::new();
    let job = env.delivered_job(1);
    let checker = env.checker.insecure_clone();
    assert_ok(env.verdict_as(&checker, job, true, LOG_HASH));
    let j = env.job(&job);
    assert_eq!(j.state, JobState::Passed);
    assert_eq!(j.log_hash, LOG_HASH);
    assert_eq!(
        (j.buyer_owed, j.seller_owed, j.fee_owed),
        (0, PRICE + DEPOSIT, 0)
    );
}

#[test]
fn checker_fails_a_delivered_job() {
    let mut env = Env::new();
    let job = env.delivered_job(1);
    let checker = env.checker.insecure_clone();
    assert_ok(env.verdict_as(&checker, job, false, LOG_HASH));
    let j = env.job(&job);
    assert_eq!(j.state, JobState::Failed);
    assert_eq!(
        (j.buyer_owed, j.seller_owed, j.fee_owed),
        (PRICE, 0, DEPOSIT)
    );
}

#[test]
fn nobody_but_the_jobs_checker_can_post_a_verdict() {
    let mut env = Env::new();
    let job = env.delivered_job(1);
    for who in [
        env.admin.insecure_clone(),
        env.buyer.insecure_clone(),
        env.seller.insecure_clone(),
        env.fee_receiver.insecure_clone(),
        env.outsider.insecure_clone(),
    ] {
        assert_err(
            env.verdict_as(&who, job, true, LOG_HASH),
            EscrowError::NotChecker,
        );
    }
}

#[test]
fn verdict_only_on_delivered_jobs_before_the_deadline() {
    let mut env = Env::new();
    let checker = env.checker.insecure_clone();
    let accepted = env.accepted_job(1);
    assert_err(
        env.verdict_as(&checker, accepted, true, LOG_HASH),
        EscrowError::InvalidState,
    );

    let job = env.delivered_job(2);
    assert_err(
        env.verdict_as(&checker, job, true, [0u8; 32]),
        EscrowError::ZeroHash,
    );
    env.set_time(T0 + VERDICT_WINDOW + 1);
    assert_err(
        env.verdict_as(&checker, job, true, LOG_HASH),
        EscrowError::DeadlinePassed,
    );

    let mut env = Env::new();
    let job = env.delivered_job(3);
    env.set_time(T0 + VERDICT_WINDOW);
    let checker = env.checker.insecure_clone();
    assert_ok(env.verdict_as(&checker, job, true, LOG_HASH));
    assert_err(
        env.verdict_as(&checker, job, false, LOG_HASH),
        EscrowError::InvalidState,
    );
}

// ---------- expire ----------

#[test]
fn anyone_expires_an_undelivered_job_after_the_deadline() {
    let mut env = Env::new();
    let job = env.accepted_job(1);
    let outsider = env.outsider.insecure_clone();
    env.set_time(T0 + DELIVER_WINDOW);
    assert_err(
        env.expire_delivery_as(&outsider, job),
        EscrowError::DeadlineNotReached,
    );
    env.set_time(T0 + DELIVER_WINDOW + 1);
    assert_ok(env.expire_delivery_as(&outsider, job));
    let j = env.job(&job);
    assert_eq!(j.state, JobState::ExpiredNoDelivery);
    assert_eq!(
        (j.buyer_owed, j.seller_owed, j.fee_owed),
        (PRICE, 0, DEPOSIT)
    );
}

#[test]
fn anyone_expires_a_job_the_checker_never_judged() {
    let mut env = Env::new();
    let job = env.delivered_job(1);
    let outsider = env.outsider.insecure_clone();
    env.set_time(T0 + VERDICT_WINDOW);
    assert_err(
        env.expire_verdict_as(&outsider, job),
        EscrowError::DeadlineNotReached,
    );
    env.set_time(T0 + VERDICT_WINDOW + 1);
    assert_ok(env.expire_verdict_as(&outsider, job));
    let j = env.job(&job);
    assert_eq!(j.state, JobState::ExpiredNoVerdict);
    assert_eq!(
        (j.buyer_owed, j.seller_owed, j.fee_owed),
        (PRICE, DEPOSIT, 0)
    );
}

#[test]
fn expire_only_from_the_matching_state() {
    let mut env = Env::new();
    let outsider = env.outsider.insecure_clone();
    env.set_time(T0 + 10 * DELIVER_WINDOW);
    let open = env.open_job(1);
    let awarded = env.awarded_job(2);
    for job in [open, awarded] {
        assert_err(
            env.expire_delivery_as(&outsider, job),
            EscrowError::InvalidState,
        );
        assert_err(
            env.expire_verdict_as(&outsider, job),
            EscrowError::InvalidState,
        );
    }
    let accepted = env.accepted_job(3);
    assert_err(
        env.expire_verdict_as(&outsider, accepted),
        EscrowError::InvalidState,
    );
    let delivered = env.delivered_job(4);
    assert_err(
        env.expire_delivery_as(&outsider, delivered),
        EscrowError::InvalidState,
    );
}

#[test]
fn terminal_states_never_change() {
    let mut env = Env::new();
    let (buyer, seller, checker, outsider) = (
        env.buyer.insecure_clone(),
        env.seller.insecure_clone(),
        env.checker.insecure_clone(),
        env.outsider.insecure_clone(),
    );
    let job = env.delivered_job(1);
    assert_ok(env.verdict_as(&checker, job, true, LOG_HASH));
    env.set_time(T0 + 100 * DELIVER_WINDOW);
    let s = seller.pubkey();
    assert_err(env.award_as(&buyer, job, s), EscrowError::InvalidState);
    assert_err(env.cancel_as(&buyer, job), EscrowError::InvalidState);
    assert_err(
        env.deliver_as(&seller, job, DELIVERY_HASH),
        EscrowError::InvalidState,
    );
    assert_err(
        env.verdict_as(&checker, job, false, LOG_HASH),
        EscrowError::InvalidState,
    );
    assert_err(
        env.expire_delivery_as(&outsider, job),
        EscrowError::InvalidState,
    );
    assert_err(
        env.expire_verdict_as(&outsider, job),
        EscrowError::InvalidState,
    );
    assert_eq!(env.state(&job), JobState::Passed);
}

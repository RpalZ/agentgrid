//! S1.1: initialize_config and update_config (system-design §2 Config, §5).

mod common;

use {
    agentgrid_escrow::{error::EscrowError, MAX_WINDOW, MIN_WINDOW},
    anchor_lang::prelude::Pubkey,
    anchor_spl::{token::spl_token, token_2022::spl_token_2022},
    common::*,
    solana_keypair::Keypair,
    solana_signer::Signer,
};

fn bare() -> Env {
    Env::bare(spl_token::ID)
}

#[test]
fn upgrade_authority_initializes_config() {
    let env = Env::new();
    let config = env.config();
    assert_eq!(config.admin, env.admin.pubkey());
    assert_eq!(config.checker, env.checker.pubkey());
    assert_eq!(config.fee_receiver, env.fee_receiver.pubkey());
    assert_eq!(config.mint, env.mint);
    assert_eq!(config.min_verdict_window, MIN_VERDICT_WINDOW);
}

#[test]
fn only_the_upgrade_authority_can_initialize() {
    let mut env = bare();
    let outsider = env.outsider.insecure_clone();
    let (mint, checker, fee) = (env.mint, env.checker.pubkey(), env.fee_receiver.pubkey());
    let res = env.initialize_config(&outsider, mint, checker, fee, MIN_VERDICT_WINDOW);
    assert_err(res, EscrowError::NotUpgradeAuthority);
}

#[test]
fn program_without_upgrade_authority_cannot_be_initialized() {
    let mut env = bare();
    env.set_upgrade_authority(None);
    let admin = env.admin.insecure_clone();
    let (mint, checker, fee) = (env.mint, env.checker.pubkey(), env.fee_receiver.pubkey());
    let res = env.initialize_config(&admin, mint, checker, fee, MIN_VERDICT_WINDOW);
    assert_err(res, EscrowError::NotUpgradeAuthority);
}

#[test]
fn config_cannot_be_initialized_twice() {
    let mut env = Env::new();
    let admin = env.admin.insecure_clone();
    let (mint, checker, fee) = (env.mint, env.checker.pubkey(), env.fee_receiver.pubkey());
    assert_fails(env.initialize_config(&admin, mint, checker, fee, MIN_VERDICT_WINDOW));
}

#[test]
fn mint_with_freeze_authority_is_rejected() {
    let mut env = bare();
    let mint = Pubkey::new_unique();
    let freezer = env.admin.pubkey();
    env.set_mint(mint, Some(freezer));
    let admin = env.admin.insecure_clone();
    let (checker, fee) = (env.checker.pubkey(), env.fee_receiver.pubkey());
    let res = env.initialize_config(&admin, mint, checker, fee, MIN_VERDICT_WINDOW);
    assert_err(res, EscrowError::MintHasFreezeAuthority);
}

#[test]
fn token_2022_mint_with_extensions_is_rejected() {
    let mut env = Env::bare(spl_token_2022::ID);
    let mint = Pubkey::new_unique();
    env.set_mint_with_extension(mint);
    let admin = env.admin.insecure_clone();
    let (checker, fee) = (env.checker.pubkey(), env.fee_receiver.pubkey());
    let res = env.initialize_config(&admin, mint, checker, fee, MIN_VERDICT_WINDOW);
    assert_err(res, EscrowError::MintHasExtensions);
}

#[test]
fn checker_and_fee_receiver_must_differ() {
    let mut env = bare();
    let admin = env.admin.insecure_clone();
    let (mint, checker) = (env.mint, env.checker.pubkey());
    let res = env.initialize_config(&admin, mint, checker, checker, MIN_VERDICT_WINDOW);
    assert_err(res, EscrowError::RolesNotDistinct);
}

#[test]
fn min_verdict_window_must_be_in_bounds() {
    for window in [MIN_WINDOW - 1, MAX_WINDOW + 1] {
        let mut env = bare();
        let admin = env.admin.insecure_clone();
        let (mint, checker, fee) = (env.mint, env.checker.pubkey(), env.fee_receiver.pubkey());
        let res = env.initialize_config(&admin, mint, checker, fee, window);
        assert_err(res, EscrowError::InvalidWindow);
    }
}

#[test]
fn only_admin_can_update_config() {
    let mut env = Env::new();
    let outsider = env.outsider.insecure_clone();
    let (o, c, f) = (
        env.outsider.pubkey(),
        env.checker.pubkey(),
        env.fee_receiver.pubkey(),
    );
    let res = env.update_config(&outsider, o, c, f, MIN_VERDICT_WINDOW);
    assert_err(res, EscrowError::NotAdmin);
}

#[test]
fn admin_can_rotate_admin_checker_and_fee_receiver() {
    let mut env = Env::new();
    let admin = env.admin.insecure_clone();
    let (new_admin, new_checker, new_fee) =
        (Keypair::new(), Pubkey::new_unique(), Pubkey::new_unique());
    assert_ok(env.update_config(&admin, new_admin.pubkey(), new_checker, new_fee, 7_200));
    let config = env.config();
    assert_eq!(config.admin, new_admin.pubkey());
    assert_eq!(config.checker, new_checker);
    assert_eq!(config.fee_receiver, new_fee);
    assert_eq!(config.min_verdict_window, 7_200);
    assert_eq!(config.mint, env.mint, "the mint never changes");

    // The old admin has lost its power.
    let (c, f) = (env.checker.pubkey(), env.fee_receiver.pubkey());
    assert_err(
        env.update_config(&admin, admin.pubkey(), c, f, 7_200),
        EscrowError::NotAdmin,
    );
}

#[test]
fn update_rejects_colliding_roles_and_bad_window() {
    let mut env = Env::new();
    let admin = env.admin.insecure_clone();
    let c = env.checker.pubkey();
    assert_err(
        env.update_config(&admin, admin.pubkey(), c, c, 7_200),
        EscrowError::RolesNotDistinct,
    );
    let f = env.fee_receiver.pubkey();
    assert_err(
        env.update_config(&admin, admin.pubkey(), c, f, 1),
        EscrowError::InvalidWindow,
    );
}

#[test]
fn running_jobs_keep_their_checker_after_rotation() {
    let mut env = Env::new();
    let job = env.open_job(1);
    let admin = env.admin.insecure_clone();
    let (new_checker, new_fee) = (Pubkey::new_unique(), Pubkey::new_unique());
    assert_ok(env.update_config(
        &admin,
        admin.pubkey(),
        new_checker,
        new_fee,
        MIN_VERDICT_WINDOW,
    ));
    let stored = env.job(&job);
    assert_eq!(stored.checker, env.checker.pubkey());
    assert_eq!(stored.fee_receiver, env.fee_receiver.pubkey());
}

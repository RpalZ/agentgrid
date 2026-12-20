//! Shared test harness: a fresh LiteSVM chain with the escrow program, a
//! payment mint, funded parties and an initialized config.
#![allow(dead_code)]

use {
    agentgrid_escrow::{
        accounts as acc, error::EscrowError, instruction as ix, CreateJobArgs, Job, JobState,
        CONFIG_SEED, JOB_SEED, VAULT_SEED,
    },
    anchor_lang::{
        prelude::Pubkey,
        solana_program::{bpf_loader_upgradeable, instruction::Instruction, system_program},
        AccountDeserialize, InstructionData, ToAccountMetas,
    },
    anchor_spl::{
        associated_token::get_associated_token_address_with_program_id,
        token::spl_token,
        token_2022::spl_token_2022::{
            self,
            state::{Account as TokenState, AccountState, Mint as MintState},
        },
    },
    litesvm::{types::FailedTransactionMetadata, LiteSVM},
    solana_account::Account,
    solana_clock::Clock,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_program_option::COption,
    solana_program_pack::Pack,
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

pub type TxResult = Result<(), Box<FailedTransactionMetadata>>;

pub const PRICE: u64 = 1_000_000;
pub const DEPOSIT: u64 = 50_000;
pub const START_BALANCE: u64 = 10_000_000;
pub const DECIMALS: u8 = 6;
pub const MIN_VERDICT_WINDOW: i64 = 3_600;
pub const DELIVER_WINDOW: i64 = 86_400;
pub const VERDICT_WINDOW: i64 = 7_200;
pub const T0: i64 = 1_800_000_000;
pub const SPEC_HASH: [u8; 32] = [1u8; 32];
pub const TESTS_HASH: [u8; 32] = [2u8; 32];
pub const DELIVERY_HASH: [u8; 32] = [3u8; 32];
pub const LOG_HASH: [u8; 32] = [4u8; 32];

pub struct Env {
    pub svm: LiteSVM,
    pub admin: Keypair,
    pub buyer: Keypair,
    pub seller: Keypair,
    pub checker: Keypair,
    pub fee_receiver: Keypair,
    pub outsider: Keypair,
    pub mint: Pubkey,
    pub token_program: Pubkey,
}

pub fn program_id() -> Pubkey {
    agentgrid_escrow::id()
}

pub fn config_pda() -> Pubkey {
    Pubkey::find_program_address(&[CONFIG_SEED], &program_id()).0
}

pub fn job_pda(buyer: &Pubkey, job_id: u64) -> Pubkey {
    Pubkey::find_program_address(
        &[JOB_SEED, buyer.as_ref(), &job_id.to_le_bytes()],
        &program_id(),
    )
    .0
}

pub fn vault_pda(job: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[VAULT_SEED, job.as_ref()], &program_id()).0
}

pub fn program_data_pda() -> Pubkey {
    Pubkey::find_program_address(&[program_id().as_ref()], &bpf_loader_upgradeable::id()).0
}

/// Asserts that a transaction failed with this program's error.
pub fn assert_err(res: TxResult, expected: EscrowError) {
    let code = anchor_lang::error::ERROR_CODE_OFFSET + expected as u32;
    match res {
        Ok(()) => panic!("expected {expected:?} ({code}), but the transaction succeeded"),
        Err(e) => {
            let got = format!("{:?}", e.err);
            assert!(
                got.contains(&format!("Custom({code})")),
                "expected {expected:?} ({code}), got {got}\nlogs: {:#?}",
                e.meta.logs
            );
        }
    }
}

/// Asserts a failure with an Anchor framework error code (e.g. 2006 ConstraintSeeds).
pub fn assert_anchor_err(res: TxResult, code: u32) {
    match res {
        Ok(()) => panic!("expected Anchor error {code}, but the transaction succeeded"),
        Err(e) => {
            let got = format!("{:?}", e.err);
            assert!(
                got.contains(&format!("Custom({code})")),
                "expected {code}, got {got}"
            );
        }
    }
}

/// Asserts that a transaction failed, for failures raised outside this program
/// (account already in use, token program errors).
pub fn assert_fails(res: TxResult) {
    assert!(res.is_err(), "expected the transaction to fail");
}

pub fn assert_ok(res: TxResult) {
    if let Err(e) = res {
        panic!("transaction failed: {:?}\nlogs: {:#?}", e.err, e.meta.logs);
    }
}

impl Env {
    /// SPL Token mint, config initialized.
    pub fn new() -> Self {
        Self::with_token_program(spl_token::ID)
    }

    pub fn with_token_program(token_program: Pubkey) -> Self {
        let mut env = Self::bare(token_program);
        let res = env.initialize_config(
            &env.admin.insecure_clone(),
            env.mint,
            env.checker.pubkey(),
            env.fee_receiver.pubkey(),
            MIN_VERDICT_WINDOW,
        );
        assert_ok(res);
        env
    }

    /// Program, mint and funded parties, but no config yet.
    pub fn bare(token_program: Pubkey) -> Self {
        let mut svm = LiteSVM::new();
        let bytes = include_bytes!(concat!(
            env!("CARGO_TARGET_TMPDIR"),
            "/../deploy/agentgrid_escrow.so"
        ));
        svm.add_program(program_id(), bytes).unwrap();

        let env_keys = [(); 6].map(|_| Keypair::new());
        let [admin, buyer, seller, checker, fee_receiver, outsider] = env_keys;
        for k in [&admin, &buyer, &seller, &checker, &fee_receiver, &outsider] {
            svm.airdrop(&k.pubkey(), 100_000_000_000).unwrap();
        }

        let mut env = Env {
            svm,
            admin,
            buyer,
            seller,
            checker,
            fee_receiver,
            outsider,
            mint: Pubkey::new_unique(),
            token_program,
        };
        env.set_upgrade_authority(Some(env.admin.pubkey()));
        env.set_mint(env.mint, None);
        for owner in [
            env.buyer.pubkey(),
            env.seller.pubkey(),
            env.outsider.pubkey(),
        ] {
            env.set_token_account(
                env.ata(&owner),
                owner,
                START_BALANCE,
                AccountState::Initialized,
            );
        }
        let fee = env.fee_receiver.pubkey();
        env.set_token_account(env.ata(&fee), fee, 0, AccountState::Initialized);
        env.set_time(T0);
        env
    }

    // ---------- chain state helpers ----------

    pub fn set_upgrade_authority(&mut self, authority: Option<Pubkey>) {
        let key = program_data_pda();
        let mut account = self.svm.get_account(&key).unwrap();
        // ProgramData metadata: u32 tag, u64 slot, Option<Pubkey> (1 + 32 bytes).
        match authority {
            Some(a) => {
                account.data[12] = 1;
                account.data[13..45].copy_from_slice(a.as_ref());
            }
            None => {
                account.data[12] = 0;
                account.data[13..45].fill(0);
            }
        }
        self.svm.set_account(key, account).unwrap();
    }

    pub fn set_mint(&mut self, mint: Pubkey, freeze_authority: Option<Pubkey>) {
        let state = MintState {
            mint_authority: COption::Some(self.admin.pubkey()),
            supply: 1_000_000_000_000,
            decimals: DECIMALS,
            is_initialized: true,
            freeze_authority: freeze_authority.map_or(COption::None, COption::Some),
        };
        let mut data = vec![0u8; MintState::LEN];
        MintState::pack(state, &mut data).unwrap();
        self.put(mint, data, self.token_program);
    }

    /// A Token-2022 mint carrying one extension (MintCloseAuthority).
    pub fn set_mint_with_extension(&mut self, mint: Pubkey) {
        let state = MintState {
            mint_authority: COption::Some(self.admin.pubkey()),
            supply: 0,
            decimals: DECIMALS,
            is_initialized: true,
            freeze_authority: COption::None,
        };
        let mut data = vec![0u8; TokenState::LEN + 1 + 4 + 32];
        MintState::pack(state, &mut data[..MintState::LEN]).unwrap();
        data[TokenState::LEN] = 1; // AccountType::Mint
        data[TokenState::LEN + 1..TokenState::LEN + 3].copy_from_slice(&3u16.to_le_bytes()); // MintCloseAuthority
        data[TokenState::LEN + 3..TokenState::LEN + 5].copy_from_slice(&32u16.to_le_bytes());
        data[TokenState::LEN + 5..].copy_from_slice(self.admin.pubkey().as_ref());
        self.put(mint, data, spl_token_2022::ID);
    }

    pub fn set_token_account(
        &mut self,
        address: Pubkey,
        owner: Pubkey,
        amount: u64,
        state: AccountState,
    ) {
        let token = TokenState {
            mint: self.mint,
            owner,
            amount,
            delegate: COption::None,
            state,
            is_native: COption::None,
            delegated_amount: 0,
            close_authority: COption::None,
        };
        let mut data = vec![0u8; TokenState::LEN];
        TokenState::pack(token, &mut data).unwrap();
        self.put(address, data, self.token_program);
    }

    fn put(&mut self, address: Pubkey, data: Vec<u8>, owner: Pubkey) {
        let lamports = self.svm.minimum_balance_for_rent_exemption(data.len());
        self.svm
            .set_account(
                address,
                Account {
                    lamports,
                    data,
                    owner,
                    executable: false,
                    rent_epoch: 0,
                },
            )
            .unwrap();
    }

    /// Removes an account, as if its owner had closed it.
    pub fn remove_account(&mut self, address: Pubkey) {
        self.svm
            .set_account(
                address,
                Account {
                    lamports: 0,
                    data: vec![],
                    owner: system_program::ID,
                    executable: false,
                    rent_epoch: 0,
                },
            )
            .unwrap();
    }

    /// Sends tokens straight to an account, bypassing the program (a donation).
    pub fn donate(&mut self, to: Pubkey, amount: u64) {
        let mut account = self.svm.get_account(&to).unwrap();
        let mut state = TokenState::unpack(&account.data[..TokenState::LEN]).unwrap();
        state.amount += amount;
        TokenState::pack(state, &mut account.data[..TokenState::LEN]).unwrap();
        self.svm.set_account(to, account).unwrap();
    }

    pub fn ata(&self, owner: &Pubkey) -> Pubkey {
        get_associated_token_address_with_program_id(owner, &self.mint, &self.token_program)
    }

    pub fn balance(&self, token_account: &Pubkey) -> u64 {
        match self.svm.get_account(token_account) {
            Some(a) if !a.data.is_empty() => {
                TokenState::unpack(&a.data[..TokenState::LEN])
                    .unwrap()
                    .amount
            }
            _ => 0,
        }
    }

    pub fn exists(&self, address: &Pubkey) -> bool {
        self.svm
            .get_account(address)
            .is_some_and(|a| a.lamports > 0)
    }

    pub fn lamports(&self, address: &Pubkey) -> u64 {
        self.svm.get_account(address).map_or(0, |a| a.lamports)
    }

    pub fn set_time(&mut self, unix_timestamp: i64) {
        let mut clock: Clock = self.svm.get_sysvar();
        clock.unix_timestamp = unix_timestamp;
        self.svm.set_sysvar(&clock);
    }

    pub fn job(&self, job: &Pubkey) -> Job {
        let account = self.svm.get_account(job).unwrap();
        Job::try_deserialize(&mut account.data.as_slice()).unwrap()
    }

    pub fn config(&self) -> agentgrid_escrow::Config {
        let account = self.svm.get_account(&config_pda()).unwrap();
        agentgrid_escrow::Config::try_deserialize(&mut account.data.as_slice()).unwrap()
    }

    /// Signs with `signers`; the first one pays the fee.
    pub fn send(&mut self, instruction: Instruction, signers: &[&Keypair]) -> TxResult {
        self.svm.expire_blockhash();
        let blockhash = self.svm.latest_blockhash();
        let msg =
            Message::new_with_blockhash(&[instruction], Some(&signers[0].pubkey()), &blockhash);
        let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), signers).unwrap();
        self.svm.send_transaction(tx).map(|_| ()).map_err(Box::new)
    }

    // ---------- instructions ----------

    pub fn initialize_config(
        &mut self,
        admin: &Keypair,
        mint: Pubkey,
        checker: Pubkey,
        fee_receiver: Pubkey,
        min_verdict_window: i64,
    ) -> TxResult {
        let instruction = Instruction::new_with_bytes(
            program_id(),
            &ix::InitializeConfig {
                checker,
                fee_receiver,
                min_verdict_window,
            }
            .data(),
            acc::InitializeConfig {
                admin: admin.pubkey(),
                config: config_pda(),
                mint,
                program: program_id(),
                program_data: program_data_pda(),
                system_program: system_program::ID,
            }
            .to_account_metas(None),
        );
        self.send(instruction, &[admin])
    }

    pub fn update_config(
        &mut self,
        signer: &Keypair,
        new_admin: Pubkey,
        checker: Pubkey,
        fee_receiver: Pubkey,
        min_verdict_window: i64,
    ) -> TxResult {
        let instruction = Instruction::new_with_bytes(
            program_id(),
            &ix::UpdateConfig {
                new_admin,
                checker,
                fee_receiver,
                min_verdict_window,
            }
            .data(),
            acc::UpdateConfig {
                admin: signer.pubkey(),
                config: config_pda(),
            }
            .to_account_metas(None),
        );
        self.send(instruction, &[signer])
    }

    pub fn args(&self, job_id: u64) -> CreateJobArgs {
        CreateJobArgs {
            job_id,
            price: PRICE,
            deposit: DEPOSIT,
            spec_hash: SPEC_HASH,
            tests_hash: TESTS_HASH,
            deliver_window: DELIVER_WINDOW,
            verdict_window: VERDICT_WINDOW,
            expected_checker: self.checker.pubkey(),
            expected_fee_receiver: self.fee_receiver.pubkey(),
        }
    }

    pub fn create_job_as(
        &mut self,
        buyer: &Keypair,
        args: CreateJobArgs,
        mint: Pubkey,
    ) -> TxResult {
        let job = job_pda(&buyer.pubkey(), args.job_id);
        let instruction = Instruction::new_with_bytes(
            program_id(),
            &ix::CreateJob { args }.data(),
            acc::CreateJob {
                buyer: buyer.pubkey(),
                config: config_pda(),
                mint,
                job,
                vault: vault_pda(&job),
                buyer_token: get_associated_token_address_with_program_id(
                    &buyer.pubkey(),
                    &mint,
                    &self.token_program,
                ),
                token_program: self.token_program,
                system_program: system_program::ID,
            }
            .to_account_metas(None),
        );
        self.send(instruction, &[buyer])
    }

    pub fn create_job_with(&mut self, args: CreateJobArgs) -> TxResult {
        let buyer = self.buyer.insecure_clone();
        let mint = self.mint;
        self.create_job_as(&buyer, args, mint)
    }

    pub fn award_as(&mut self, signer: &Keypair, job: Pubkey, seller: Pubkey) -> TxResult {
        let instruction = Instruction::new_with_bytes(
            program_id(),
            &ix::Award { seller }.data(),
            acc::Award {
                buyer: signer.pubkey(),
                job,
            }
            .to_account_metas(None),
        );
        self.send(instruction, &[signer])
    }

    pub fn accept_as(&mut self, signer: &Keypair, job: Pubkey) -> TxResult {
        let instruction = Instruction::new_with_bytes(
            program_id(),
            &ix::Accept {}.data(),
            acc::Accept {
                seller: signer.pubkey(),
                job,
                mint: self.mint,
                vault: vault_pda(&job),
                seller_token: self.ata(&signer.pubkey()),
                token_program: self.token_program,
            }
            .to_account_metas(None),
        );
        self.send(instruction, &[signer])
    }

    pub fn cancel_as(&mut self, signer: &Keypair, job: Pubkey) -> TxResult {
        let instruction = Instruction::new_with_bytes(
            program_id(),
            &ix::Cancel {}.data(),
            acc::Cancel {
                buyer: signer.pubkey(),
                job,
                vault: vault_pda(&job),
            }
            .to_account_metas(None),
        );
        self.send(instruction, &[signer])
    }

    pub fn deliver_as(
        &mut self,
        signer: &Keypair,
        job: Pubkey,
        delivery_hash: [u8; 32],
    ) -> TxResult {
        let instruction = Instruction::new_with_bytes(
            program_id(),
            &ix::Deliver { delivery_hash }.data(),
            acc::Deliver {
                seller: signer.pubkey(),
                job,
            }
            .to_account_metas(None),
        );
        self.send(instruction, &[signer])
    }

    pub fn verdict_as(
        &mut self,
        signer: &Keypair,
        job: Pubkey,
        passed: bool,
        log_hash: [u8; 32],
    ) -> TxResult {
        let instruction = Instruction::new_with_bytes(
            program_id(),
            &ix::PostVerdict { passed, log_hash }.data(),
            acc::PostVerdict {
                checker: signer.pubkey(),
                job,
                vault: vault_pda(&job),
            }
            .to_account_metas(None),
        );
        self.send(instruction, &[signer])
    }

    pub fn expire_delivery_as(&mut self, signer: &Keypair, job: Pubkey) -> TxResult {
        let instruction = Instruction::new_with_bytes(
            program_id(),
            &ix::ExpireDelivery {}.data(),
            acc::Expire {
                job,
                vault: vault_pda(&job),
            }
            .to_account_metas(None),
        );
        self.send(instruction, &[signer])
    }

    pub fn expire_verdict_as(&mut self, signer: &Keypair, job: Pubkey) -> TxResult {
        let instruction = Instruction::new_with_bytes(
            program_id(),
            &ix::ExpireVerdict {}.data(),
            acc::Expire {
                job,
                vault: vault_pda(&job),
            }
            .to_account_metas(None),
        );
        self.send(instruction, &[signer])
    }

    pub fn claim_to(&mut self, signer: &Keypair, job: Pubkey, destination: Pubkey) -> TxResult {
        let buyer = self.job(&job).buyer;
        let instruction = Instruction::new_with_bytes(
            program_id(),
            &ix::Claim {}.data(),
            acc::Claim {
                claimer: signer.pubkey(),
                job,
                mint: self.mint,
                vault: vault_pda(&job),
                destination,
                buyer,
                token_program: self.token_program,
            }
            .to_account_metas(None),
        );
        self.send(instruction, &[signer])
    }

    pub fn claim(&mut self, signer: &Keypair, job: Pubkey) -> TxResult {
        let destination = self.ata(&signer.pubkey());
        self.claim_to(signer, job, destination)
    }

    // ---------- reach a state in one call ----------

    pub fn open_job(&mut self, job_id: u64) -> Pubkey {
        let args = self.args(job_id);
        assert_ok(self.create_job_with(args));
        job_pda(&self.buyer.pubkey(), job_id)
    }

    pub fn awarded_job(&mut self, job_id: u64) -> Pubkey {
        let job = self.open_job(job_id);
        let (buyer, seller) = (self.buyer.insecure_clone(), self.seller.pubkey());
        assert_ok(self.award_as(&buyer, job, seller));
        job
    }

    pub fn accepted_job(&mut self, job_id: u64) -> Pubkey {
        let job = self.awarded_job(job_id);
        let seller = self.seller.insecure_clone();
        assert_ok(self.accept_as(&seller, job));
        job
    }

    pub fn delivered_job(&mut self, job_id: u64) -> Pubkey {
        let job = self.accepted_job(job_id);
        let seller = self.seller.insecure_clone();
        assert_ok(self.deliver_as(&seller, job, DELIVERY_HASH));
        job
    }

    pub fn state(&self, job: &Pubkey) -> JobState {
        self.job(job).state
    }
}

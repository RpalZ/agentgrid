//! The one place that decides who is owed what when a job ends (system-design §3).

use anchor_lang::prelude::*;

use crate::{
    error::EscrowError,
    state::{Job, JobState},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Exit {
    Cancel,
    Pass,
    Fail,
    ExpireNoDelivery,
    ExpireNoVerdict,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Owed {
    pub buyer: u64,
    pub seller: u64,
    pub fee: u64,
}

/// Splits the vault balance for an exit. Anything beyond what the job locked
/// (someone sent extra tokens) is owed to the buyer.
pub fn payout(exit: Exit, price: u64, deposit: u64, vault_balance: u64) -> Result<Owed> {
    let locked = match exit {
        Exit::Cancel => price,
        _ => price.checked_add(deposit).ok_or(EscrowError::Overflow)?,
    };
    let surplus = vault_balance
        .checked_sub(locked)
        .ok_or(EscrowError::VaultShortfall)?;
    let price_and_surplus = price.checked_add(surplus).ok_or(EscrowError::Overflow)?;
    let owed = match exit {
        Exit::Cancel => Owed {
            buyer: price_and_surplus,
            ..Owed::default()
        },
        Exit::Pass => Owed {
            buyer: surplus,
            seller: locked,
            fee: 0,
        },
        Exit::Fail | Exit::ExpireNoDelivery => Owed {
            buyer: price_and_surplus,
            seller: 0,
            fee: deposit,
        },
        Exit::ExpireNoVerdict => Owed {
            buyer: price_and_surplus,
            seller: deposit,
            fee: 0,
        },
    };
    Ok(owed)
}

/// Moves a job into its terminal state and records the owed amounts.
pub fn settle(job: &mut Job, exit: Exit, vault_balance: u64, now: i64) -> Result<()> {
    let owed = payout(exit, job.price, job.deposit, vault_balance)?;
    job.buyer_owed = owed.buyer;
    job.seller_owed = owed.seller;
    job.fee_owed = owed.fee;
    job.settled_at = now;
    job.state = match exit {
        Exit::Cancel => JobState::Cancelled,
        Exit::Pass => JobState::Passed,
        Exit::Fail => JobState::Failed,
        Exit::ExpireNoDelivery => JobState::ExpiredNoDelivery,
        Exit::ExpireNoVerdict => JobState::ExpiredNoVerdict,
    };
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_exit_splits_price_deposit_and_surplus() {
        let (p, d, s) = (1_000, 50, 7);
        assert_eq!(
            payout(Exit::Cancel, p, d, p + s).unwrap(),
            Owed {
                buyer: p + s,
                seller: 0,
                fee: 0
            }
        );
        assert_eq!(
            payout(Exit::Pass, p, d, p + d + s).unwrap(),
            Owed {
                buyer: s,
                seller: p + d,
                fee: 0
            }
        );
        assert_eq!(
            payout(Exit::Fail, p, d, p + d + s).unwrap(),
            Owed {
                buyer: p + s,
                seller: 0,
                fee: d
            }
        );
        assert_eq!(
            payout(Exit::ExpireNoDelivery, p, d, p + d + s).unwrap(),
            Owed {
                buyer: p + s,
                seller: 0,
                fee: d
            }
        );
        assert_eq!(
            payout(Exit::ExpireNoVerdict, p, d, p + d + s).unwrap(),
            Owed {
                buyer: p + s,
                seller: d,
                fee: 0
            }
        );
    }

    #[test]
    fn deposit_never_reaches_the_buyer() {
        for exit in [
            Exit::Pass,
            Exit::Fail,
            Exit::ExpireNoDelivery,
            Exit::ExpireNoVerdict,
        ] {
            let owed = payout(exit, 1_000, 50, 1_050).unwrap();
            assert!(
                owed.buyer <= 1_000,
                "{exit:?} gave the buyer part of the deposit"
            );
            assert_eq!(owed.buyer + owed.seller + owed.fee, 1_050);
        }
    }

    #[test]
    fn short_vault_is_an_error() {
        assert!(payout(Exit::Pass, 1_000, 50, 1_049).is_err());
        assert!(payout(Exit::Cancel, 1_000, 0, 999).is_err());
    }
}

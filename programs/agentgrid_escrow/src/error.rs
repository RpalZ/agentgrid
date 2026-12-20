use anchor_lang::prelude::*;

#[error_code]
pub enum EscrowError {
    #[msg("Only the program's upgrade authority can initialize the config")]
    NotUpgradeAuthority,
    #[msg("Only the config admin can do this")]
    NotAdmin,
    #[msg("The payment mint must not have a freeze authority")]
    MintHasFreezeAuthority,
    #[msg("The payment mint must not have Token-2022 extensions")]
    MintHasExtensions,
    #[msg("The token program does not own the mint")]
    WrongTokenProgram,
    #[msg("The mint is not the configured payment mint")]
    WrongMint,
    #[msg("Buyer, seller, checker and fee receiver must be four different keys")]
    RolesNotDistinct,
    #[msg("Window is outside the allowed bounds")]
    InvalidWindow,
    #[msg("Price must be greater than zero")]
    ZeroPrice,
    #[msg("Hash must not be all zeros")]
    ZeroHash,
    #[msg("Checker or fee receiver differs from what the buyer expected")]
    ConfigMismatch,
    #[msg("The job is not in a state that allows this")]
    InvalidState,
    #[msg("Only the job's buyer can do this")]
    NotBuyer,
    #[msg("Only the job's seller can do this")]
    NotSeller,
    #[msg("Only the job's checker can do this")]
    NotChecker,
    #[msg("Signer is not the buyer, seller or fee receiver of this job")]
    NotAParty,
    #[msg("The deadline has passed")]
    DeadlinePassed,
    #[msg("The deadline has not passed yet")]
    DeadlineNotReached,
    #[msg("The vault did not receive the exact amount sent")]
    TransferShortfall,
    #[msg("The vault holds less than the job has locked")]
    VaultShortfall,
    #[msg("Nothing to claim for this signer")]
    NothingToClaim,
    #[msg("Arithmetic overflow")]
    Overflow,
    #[msg("A claim cannot be paid into the job's own vault")]
    DestinationIsVault,
}

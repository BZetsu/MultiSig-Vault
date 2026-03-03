use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Not an authorized signer")]
    NotAuthorizedSigner,
    #[msg("Already approved")]
    AlreadyApproved,
    #[msg("Insufficient approvals")]
    InsufficientApprovals,
    #[msg("Invalid 2FA code")]
    Invalid2FACode,
    #[msg("Spend limit exceeded")]
    SpendLimitExceeded,
    #[msg("Proposal already executed")]
    ProposalAlreadyExecuted,
    #[msg("Invalid threshold")]
    InvalidThreshold,
    #[msg("Invalid amount")]
    InvalidAmount,
}


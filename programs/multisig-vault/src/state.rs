use anchor_lang::prelude::*;

#[account]
pub struct VaultState {
    pub creator: Pubkey,
    pub signers: Vec<Pubkey>,
    pub threshold: u8,
    pub totp_code: u64,
    pub spend_limit: u64,
    pub spent_in_window: u64,
    pub window_start: i64,
    pub release_nonce: u64,
    pub proposal_count: u64,
    pub bump: u8,
    pub authority_bump: u8,
}

#[account]
pub struct ProposalState {
    pub vault: Pubkey,
    pub proposer: Pubkey,
    pub destination: Pubkey,
    pub amount: u64,
    pub approvals: Vec<Pubkey>,
    pub executed: bool,
    pub proposal_id: u64,
    pub bump: u8,
}

#[account]
pub struct ProgramAuthority {
    pub bump: u8,
}


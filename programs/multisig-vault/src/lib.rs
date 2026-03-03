pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use error::*;
pub use instructions::*;
pub use state::*;

declare_id!("6p7fCjYTpz1V9HeyRzN2Z9CpDK6zaUPGwDHHQK1KQ4hL");

#[program]
pub mod multisig_vault {
    use super::*;

    pub fn initialize_vault(
        ctx: Context<InitializeVault>,
        signers: Vec<Pubkey>,
        threshold: u8,
        spend_limit: u64,
        initial_totp: u64,
    ) -> Result<()> {
        initialize_vault::handler(ctx, signers, threshold, spend_limit, initial_totp)
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        deposit::handler(ctx, amount)
    }

    pub fn create_proposal(
        ctx: Context<CreateProposal>,
        destination: Pubkey,
        amount: u64,
    ) -> Result<()> {
        create_proposal::handler(ctx, destination, amount)
    }

    pub fn approve_proposal(ctx: Context<ApproveProposal>) -> Result<()> {
        approve_proposal::handler(ctx)
    }

    pub fn execute_withdrawal(
        ctx: Context<ExecuteWithdrawal>,
        totp_code: u64,
    ) -> Result<()> {
        execute_withdrawal::handler(ctx, totp_code)
    }
}
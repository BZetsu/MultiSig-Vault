use anchor_lang::prelude::*;
use crate::error::ErrorCode;
use crate::{constants::*, error::*, state::*};

#[derive(Accounts)]
pub struct CreateProposal<'info> {

    #[account(mut)]
    pub proposer: Signer<'info>,

    #[account(
        mut,
        seeds = [VAULT_SEED, vault.creator.as_ref()],
        bump = vault.bump,
    )]
    pub vault: Account<'info, VaultState>,

    #[account(
        init,
        payer = proposer,
        space = 8 + 32 + 32 + 32 + 8 + (4 + 5 * 32) + 1 + 8 + 1,
        seeds = [PROPOSAL_SEED, vault.key().as_ref(), &vault.proposal_count.to_le_bytes()],
        bump
    )]
    pub proposal: Account<'info, ProposalState>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<CreateProposal>,
    destination: Pubkey,
    amount: u64,
) -> Result<()> {
    require!(
        ctx.accounts.vault.signers.contains(&ctx.accounts.proposer.key()),
        ErrorCode::NotAuthorizedSigner,
    );
    require!(amount > 0, ErrorCode::InvalidAmount);
    require!(
        amount <= ctx.accounts.vault.spend_limit,
        ErrorCode::InvalidAmount,
    );

    let vault = &mut ctx.accounts.vault;
    let proposal_id = vault.proposal_count;
    let proposal = &mut ctx.accounts.proposal;
    proposal.vault = vault.key();
    proposal.proposer = ctx.accounts.proposer.key();
    proposal.destination = destination;
    proposal.amount = amount;
    proposal.approvals = vec![ctx.accounts.proposer.key()];
    proposal.executed = false;
    proposal.proposal_id = proposal_id;
    proposal.bump = ctx.bumps.proposal;
    vault.proposal_count = vault.proposal_count.saturating_add(1);
    Ok(())
}
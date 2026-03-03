use anchor_lang::prelude::*;
use crate::error::ErrorCode;
use crate::{constants::*, state::*};

#[derive(Accounts)]
pub struct ApproveProposal<'info> {
    #[account(
        seeds = [VAULT_SEED, vault.creator.as_ref()],
        bump = vault.bump,
    )]
    pub vault: Account<'info, VaultState>,

    #[account(
        mut,
        seeds = [
            PROPOSAL_SEED,
            proposal.vault.as_ref(),
            &proposal.proposal_id.to_le_bytes(),
        ],
        bump = proposal.bump,
    )]
    pub proposal: Account<'info, ProposalState>,

    pub approver: Signer<'info>,
}

pub fn handler(ctx: Context<ApproveProposal>) -> Result<()> {
    require!(
        ctx.accounts.vault.signers.contains(&ctx.accounts.approver.key()),
        ErrorCode::NotAuthorizedSigner,
    );
    require!(
        !ctx.accounts.proposal.approvals.contains(&ctx.accounts.approver.key()),
        ErrorCode::AlreadyApproved,
    );
    require!(
        !ctx.accounts.proposal.executed,
        ErrorCode::ProposalAlreadyExecuted,
    );

    ctx.accounts.proposal.approvals.push(ctx.accounts.approver.key());

    Ok(())
}
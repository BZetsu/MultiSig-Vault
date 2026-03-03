use anchor_lang::prelude::*;
use crate::error::ErrorCode;
use crate::{constants::*, state::*};

#[derive(Accounts)]
pub struct ExecuteWithdrawal<'info> {
    #[account(
        mut,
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

    #[account(
        mut,
        seeds = [AUTHORITY_SEED, vault.key().as_ref()],
        bump = vault.authority_bump,
    )]
    pub authority: SystemAccount<'info>,

    /// Receives the SOL. Must match proposal.destination.
    #[account(
        mut,
        address = proposal.destination,
    )]
    pub destination: SystemAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<ExecuteWithdrawal>, totp_code: u64) -> Result<()> {
    let proposal = &ctx.accounts.proposal;
    let vault = &ctx.accounts.vault;

    require!(!proposal.executed, ErrorCode::ProposalAlreadyExecuted);
    require!(
        proposal.approvals.len() >= vault.threshold as usize,
        ErrorCode::InsufficientApprovals,
    );
    require!(totp_code == vault.totp_code, ErrorCode::Invalid2FACode);

    let clock = Clock::get()?;
    let now = clock.unix_timestamp;
    let vault = &mut ctx.accounts.vault;

    if now - vault.window_start >= 86400 {
        vault.spent_in_window = 0;
        vault.window_start = now;
    }

    require!(
        vault.spent_in_window
            .checked_add(proposal.amount)
            .map(|s| s <= vault.spend_limit)
            == Some(true),
        ErrorCode::SpendLimitExceeded,
    );

    let proposal = &ctx.accounts.proposal;
    let vault = &ctx.accounts.vault;

    let vault_key = vault.key();
    let seeds = &[
        AUTHORITY_SEED,
        vault_key.as_ref(),
        &[vault.authority_bump],
    ];
    let signer_seeds = &[&seeds[..]];

    anchor_lang::system_program::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.system_program.to_account_info(),
            anchor_lang::system_program::Transfer {
                from: ctx.accounts.authority.to_account_info(),
                to: ctx.accounts.destination.to_account_info(),
            },
            signer_seeds,
        ),
        proposal.amount,
    )?;

    let proposal = &mut ctx.accounts.proposal;
    let vault = &mut ctx.accounts.vault;

    proposal.executed = true;
    vault.spent_in_window = vault.spent_in_window.saturating_add(proposal.amount);
    vault.release_nonce = vault.release_nonce.saturating_add(1);
    vault.totp_code = vault.release_nonce * 7 + 111111;

    Ok(())
}
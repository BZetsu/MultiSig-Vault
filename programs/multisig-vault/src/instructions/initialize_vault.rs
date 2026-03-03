use anchor_lang::prelude::*;
use crate::error::ErrorCode;
use crate::{constants::*, error::*, state::*};

#[derive(Accounts)]
pub struct InitializeVault<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,

    #[account(
        init,
        payer = creator,
        space = 8 + 32 + (4 + 5 * 32) + 1 + 8 + 8 + 8 + 8 + 8 + 8 + 1 + 1,
        seeds = [VAULT_SEED, creator.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, VaultState>,

    #[account(
        mut,
        seeds = [AUTHORITY_SEED, vault.key().as_ref()],
        bump
    )]
    /// CHECK: Created in handler as system-owned (no data) so transfer "from" is valid.
    pub authority: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<InitializeVault>,
    signers: Vec<Pubkey>,
    threshold: u8,
    spend_limit: u64,
    initial_totp: u64,
) -> Result<()> {
    require!(signers.len() >= threshold as usize, ErrorCode::InvalidThreshold);
    require!(threshold > 0, ErrorCode::InvalidThreshold);
    require!(signers.len() <= MAX_SIGNERS, ErrorCode::InvalidThreshold);
    require!(spend_limit > 0, ErrorCode::InvalidAmount);
    let vault = &mut ctx.accounts.vault;
    vault.creator = ctx.accounts.creator.key();
    vault.signers = signers;
    vault.threshold = threshold;
    vault.totp_code = initial_totp;
    vault.spend_limit = spend_limit;
    vault.spent_in_window = 0;
    vault.window_start = Clock::get()?.unix_timestamp;
    vault.release_nonce = 0;
    vault.proposal_count = 0;
    vault.bump = ctx.bumps.vault;
    vault.authority_bump = ctx.bumps.authority;

    let rent = Rent::get()?;
    let rent_exempt = rent.minimum_balance(0);
    let create_ix = anchor_lang::solana_program::system_instruction::create_account(
        &ctx.accounts.creator.key(),
        &ctx.accounts.authority.key(),
        rent_exempt,
        0,
        &anchor_lang::solana_program::system_program::id(),
    );
    let vault_key = vault.key();
    let seeds = &[
        AUTHORITY_SEED,
        vault_key.as_ref(),
        &[ctx.bumps.authority],
    ];
    let signer_seeds = &[&seeds[..]];
    anchor_lang::solana_program::program::invoke_signed(
        &create_ix,
        &[
            ctx.accounts.creator.to_account_info(),
            ctx.accounts.authority.to_account_info(),
        ],
        signer_seeds,
    )?;

    Ok(())
}


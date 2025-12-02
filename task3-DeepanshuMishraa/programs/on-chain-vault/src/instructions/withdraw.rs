use std::ops::Add;

//-------------------------------------------------------------------------------
use crate::errors::VaultError;
use crate::events::WithdrawEvent;
use crate::state::Vault;
///
/// TASK: Implement the withdraw functionality for the on-chain vault
///
/// Requirements:
/// - Verify that the vault is not locked
/// - Verify that the vault has enough balance to withdraw
/// - Transfer lamports from vault to vault authority
/// - Emit a withdraw event after successful transfer
///
///-------------------------------------------------------------------------------
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub vault_authority: Signer<'info>,
    #[account(mut, seeds = [b"vault", vault_authority.key().as_ref()], bump)]
    pub vault: Account<'info, Vault>,
    pub system_program: Program<'info, System>,
}

pub fn _withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let vault_authority = &mut ctx.accounts.vault_authority;
    let vault = &mut ctx.accounts.vault;

    let vault_balance = vault.get_lamports();

    if vault.locked {
        return Err(VaultError::VaultLocked.into());
    }

    if vault_balance < amount {
        return Err(VaultError::InsufficientBalance.into());
    }

    let rent_exemption = Rent::get()?.minimum_balance(Vault::INIT_SPACE + 8);

    let withdraw_amount = amount.min(vault_balance - rent_exemption);
    let withdraw_amount = withdraw_amount.min(vault_balance);

    vault.sub_lamports(withdraw_amount)?;
    vault_authority.add_lamports(withdraw_amount)?;

    emit!(WithdrawEvent {
        amount: withdraw_amount,
        vault: vault.key(),
        vault_authority: vault.vault_authority,
    });

    Ok(())
}

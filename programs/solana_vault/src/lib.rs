pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("HbwLwZBea1gEAHeUuM5oryj5JpnANFHzegtXTTTeqthF");

#[program]
pub mod solana_vault {
    use super::*;

    pub fn initialize(ctx: Context<InitializeAccounts>) -> Result<()> {
        ctx.accounts.initialize(&ctx.bumps);

        Ok(())
    }

    //deposit
    pub fn deposit(ctx: Context<DepositAccounts>, amount: u64) -> Result<()> {
        ctx.accounts.deposit(amount)
    }

    // withdraw
    pub fn withdraw(ctx: Context<WithdrawAccounts>, amount: u64) -> Result<()> {
        ctx.accounts.withdraw(amount)
    }

    // close
    pub fn close(ctx: Context<CloseAccounts>) -> Result<()> {
        ctx.accounts.close()
    }
}

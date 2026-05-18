use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

use crate::VaultState;

#[derive(Accounts)]
pub struct DepositAccounts<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [b"vault", vault_state.key().as_ref()],
        bump = vault_state.vault_bump
    )]
    pub vault_account: SystemAccount<'info>,

    #[account(
       seeds = [b"state", user.key().as_ref()],
       bump = vault_state.state_bump
    )]
    pub vault_state: Account<'info, VaultState>,

    system_program: Program<'info, System>,
}

impl<'info> DepositAccounts<'info> {
    pub fn deposit(&mut self, amount: u64) -> Result<()> {
        let cpi_accounts = Transfer {
            from: self.user.to_account_info(),
            to: self.vault_account.to_account_info(),
        };

        let cpi_context = CpiContext::new(System::id(), cpi_accounts);

        transfer(cpi_context, amount)?;

        Ok(())
    }
}

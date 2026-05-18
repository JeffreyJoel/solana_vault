use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

use crate::VaultState;

#[derive(Accounts)]
pub struct CloseAccounts<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [b"vault", vault_state.key().as_ref()],
        bump = vault_state.vault_bump
    )]
    pub vault_account: SystemAccount<'info>,

    #[account(
        mut,
       seeds = [b"state", user.key().as_ref()],
       bump = vault_state.state_bump,
       close = user
    )]
    pub vault_state: Account<'info, VaultState>,

    system_program: Program<'info, System>,
}

impl<'info> CloseAccounts<'info> {
    pub fn close(&mut self) -> Result<()> {
        let cpi_accounts = Transfer {
            from: self.vault_account.to_account_info(),
            to: self.user.to_account_info(),
        };

        let seeds = &[
            b"vault",
            self.vault_state.to_account_info().key.as_ref(),
            &[self.vault_state.vault_bump],
        ];

        let signer_seeds = &[&seeds[..]];

        let cpi_context = CpiContext::new_with_signer(System::id(), cpi_accounts, signer_seeds);

        transfer(cpi_context, self.vault_account.lamports())?;

        Ok(())
    }
}

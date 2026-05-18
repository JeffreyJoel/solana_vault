use anchor_lang::prelude::*;

use crate::VaultState;

#[derive(Accounts)]
pub struct InitializeAccounts<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
       init,
       payer = user,
       seeds = [b"state", user.key().as_ref()],
       bump,
       space = 8 + VaultState::INIT_SPACE
    )]
    pub vault_state: Account<'info, VaultState>,

    #[account(
        seeds = [b"vault", vault_state.key().as_ref()],
        bump
    )]
    pub vault_account: SystemAccount<'info>,

    pub system_program: Program<'info, System>,
}

impl<'info> InitializeAccounts<'info> {
    pub fn initialize(&mut self, bumps: &InitializeAccountsBumps) -> Result<()> {
        // Save data to state
        self.vault_state.vault_bump = bumps.vault_account;
        self.vault_state.state_bump = bumps.vault_state;

        Ok(())
    }
}

# Solana Vault

A simple SOL vault built with Anchor. Each user gets their own PDA-derived vault account to deposit and withdraw SOL.

Program ID: `HbwLwZBea1gEAHeUuM5oryj5JpnANFHzegtXTTTeqthF`

## Instructions

- `initialize`: create the vault state and vault PDA for the signer.
- `deposit(amount)`: move `amount` lamports from the signer into their vault.
- `withdraw(amount)`: move `amount` lamports from the vault back to the signer.
- `close` — drain the vault, close the state account, and return rent to the user.

## Layout

```
programs/solana_vault/src/
  lib.rs            program entrypoints
  instructions/     initialize, deposit, withdraw, close
  state.rs          VaultState account
  constants.rs      PDA seeds
  error.rs          custom errors
```

## Build and test

```
anchor build
anchor test
```

Tests live in `programs/solana_vault/tests/`.

![Passing tests](Passing%20tests.png)
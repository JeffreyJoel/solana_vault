use {
    anchor_lang::{
        prelude::msg, solana_program::instruction::Instruction,
        system_program::ID as SYSTEM_PROGRAM_ID, AccountDeserialize, InstructionData, Key,
        ToAccountMetas,
    },
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::Message,
    solana_pubkey::Pubkey,
    solana_signer::Signer,
    solana_transaction::Transaction,
};

fn setup() -> (LiteSVM, Keypair) {
    let program_id = solana_vault::id();
    let payer = Keypair::new();
    let mut svm = LiteSVM::new();
    let bytes = include_bytes!("../../../target/deploy/solana_vault.so");
    svm.add_program(program_id, bytes).unwrap();
    svm.airdrop(&payer.pubkey(), 10_000_000_000).unwrap();
    (svm, payer)
}

#[test]
fn test_initialize() {
    let (mut svm, payer) = setup();
    let program_id = solana_vault::id();

    let user = payer.pubkey();

    let (vault_state_pda, state_bump) =
        Pubkey::find_program_address(&[b"state", user.as_ref()], &program_id);

    let (vault_account_pda, vault_bump) =
        Pubkey::find_program_address(&[b"vault", vault_state_pda.as_ref()], &program_id);

    // Initialize
    let init_instructions = Instruction {
        program_id,
        accounts: solana_vault::accounts::InitializeAccounts {
            user,
            vault_state: vault_state_pda,
            vault_account: vault_account_pda,
            system_program: SYSTEM_PROGRAM_ID,
        }
        .to_account_metas(None),
        data: solana_vault::instruction::Initialize {}.data(),
    };

    let message = Message::new(&[init_instructions], Some((&payer.pubkey())));
    let recent_blockhash = svm.latest_blockhash();
    let transaction = Transaction::new(&[&payer], message, recent_blockhash);

    let tx_1 = svm.send_transaction(transaction).unwrap();

    msg!("Initialize transaction, sucessful");
    msg!("Tx signature: {}", tx_1.signature);

    let vault_state_account = svm.get_account(&vault_state_pda).unwrap();
    let vault_state =
        solana_vault::VaultState::try_deserialize(&mut vault_state_account.data.as_ref()).unwrap();

    assert_eq!(vault_state.vault_bump, vault_bump);
    assert_eq!(vault_state.state_bump, state_bump);

    // deposit
    let deposit_amount: u64 = 1000_000_000;

    let deposit_instructions = Instruction {
        program_id,
        accounts: solana_vault::accounts::DepositAccounts {
            user,
            vault_state: vault_state_pda,
            vault_account: vault_account_pda,
            system_program: SYSTEM_PROGRAM_ID,
        }
        .to_account_metas(None),
        data: solana_vault::instruction::Deposit {
            amount: deposit_amount,
        }
        .data(),
    };

    let deposit_message = Message::new(&[deposit_instructions], Some((&payer.pubkey())));
    let recent_blockhash = svm.latest_blockhash();
    let deposit_transaction = Transaction::new(&[&payer], deposit_message, recent_blockhash);
    let tx_2 = svm.send_transaction(deposit_transaction).unwrap();

    msg!("Deposit transaction, sucessful");
    msg!("Tx signature: {}", tx_2.signature);

    let vault_balance_after_deposit = svm.get_balance(&vault_account_pda).unwrap();
    assert_eq!(vault_balance_after_deposit, deposit_amount);

    msg!("Balance after deposit {}", vault_balance_after_deposit);

    // withdraw
    let withdrawal_amount: u64 = 100_000_000;

    let withdrawal_instructions = Instruction {
        program_id,
        accounts: solana_vault::accounts::WithdrawAccounts {
            user,
            vault_state: vault_state_pda,
            vault_account: vault_account_pda,
            system_program: SYSTEM_PROGRAM_ID,
        }
        .to_account_metas(None),
        data: solana_vault::instruction::Withdraw {
            amount: withdrawal_amount,
        }
        .data(),
    };

    let withdrawal_message = Message::new(&[withdrawal_instructions], Some((&payer.pubkey())));
    let recent_blockhash = svm.latest_blockhash();
    let withdrawal_transaction = Transaction::new(&[&payer], withdrawal_message, recent_blockhash);
    let tx_3 = svm.send_transaction(withdrawal_transaction).unwrap();

    msg!("Withdrawal transaction, sucessful");
    msg!("Tx signature: {}", tx_3.signature);

    let vault_balance_after_withdraw = svm.get_balance(&vault_account_pda).unwrap();
    assert_eq!(
        vault_balance_after_withdraw,
        deposit_amount - withdrawal_amount
    );

    msg!("Balance after withdrawal {}", vault_balance_after_withdraw);

    // close
    let close_amount = svm.get_balance(&vault_account_pda).unwrap();

    let user_balance_before_close = svm.get_balance(&user.key()).unwrap();

    let close_instructions = Instruction {
        program_id,
        accounts: solana_vault::accounts::CloseAccounts {
            user,
            vault_state: vault_state_pda,
            vault_account: vault_account_pda,
            system_program: SYSTEM_PROGRAM_ID,
        }
        .to_account_metas(None),
        data: solana_vault::instruction::Close {}.data(),
    };

    let close_message = Message::new(&[close_instructions], Some((&payer.pubkey())));
    let recent_blockhash = svm.latest_blockhash();
    let close_transaction = Transaction::new(&[&payer], close_message, recent_blockhash);
    let tx_4 = svm.send_transaction(close_transaction).unwrap();

    msg!("Close transaction, sucessful");
    msg!("Tx signature: {}", tx_4.signature);

    assert!(svm.get_account(&vault_account_pda).is_none());
    assert!(svm.get_account(&vault_state_pda).is_none());

    let user_balance_after_close = svm.get_balance(&user.key()).unwrap();

    assert!(user_balance_after_close > user_balance_before_close);

    msg!("Balance after close {}", user_balance_after_close);
    msg!("Balance before close {}", user_balance_before_close);
}

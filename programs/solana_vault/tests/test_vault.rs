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

struct TestCtx {
    svm: LiteSVM,
    payer: Keypair,
    program_id: Pubkey,
    vault_state_pda: Pubkey,
    vault_account_pda: Pubkey,
    state_bump: u8,
    vault_bump: u8,
}

fn setup() -> TestCtx {
    let program_id = solana_vault::id();
    let payer = Keypair::new();
    let mut svm = LiteSVM::new();
    let bytes = include_bytes!("../../../target/deploy/solana_vault.so");
    svm.add_program(program_id, bytes).unwrap();
    svm.airdrop(&payer.pubkey(), 10_000_000_000).unwrap();

    let user = payer.pubkey();
    let (vault_state_pda, state_bump) =
        Pubkey::find_program_address(&[b"state", user.as_ref()], &program_id);
    let (vault_account_pda, vault_bump) =
        Pubkey::find_program_address(&[b"vault", vault_state_pda.as_ref()], &program_id);

    TestCtx {
        svm,
        payer,
        program_id,
        vault_state_pda,
        vault_account_pda,
        state_bump,
        vault_bump,
    }
}

fn initialize(ctx: &mut TestCtx) {
    let ix = Instruction {
        program_id: ctx.program_id,
        accounts: solana_vault::accounts::InitializeAccounts {
            user: ctx.payer.pubkey(),
            vault_state: ctx.vault_state_pda,
            vault_account: ctx.vault_account_pda,
            system_program: SYSTEM_PROGRAM_ID,
        }
        .to_account_metas(None),
        data: solana_vault::instruction::Initialize {}.data(),
    };
    let message = Message::new(&[ix], Some(&ctx.payer.pubkey()));
    let blockhash = ctx.svm.latest_blockhash();
    let tx = Transaction::new(&[&ctx.payer], message, blockhash);
    ctx.svm.send_transaction(tx).unwrap();
}

fn deposit(ctx: &mut TestCtx, amount: u64) {
    let ix = Instruction {
        program_id: ctx.program_id,
        accounts: solana_vault::accounts::DepositAccounts {
            user: ctx.payer.pubkey(),
            vault_state: ctx.vault_state_pda,
            vault_account: ctx.vault_account_pda,
            system_program: SYSTEM_PROGRAM_ID,
        }
        .to_account_metas(None),
        data: solana_vault::instruction::Deposit { amount }.data(),
    };
    let message = Message::new(&[ix], Some(&ctx.payer.pubkey()));
    let blockhash = ctx.svm.latest_blockhash();
    let tx = Transaction::new(&[&ctx.payer], message, blockhash);
    ctx.svm.send_transaction(tx).unwrap();
}

fn withdraw(ctx: &mut TestCtx, amount: u64) {
    let ix = Instruction {
        program_id: ctx.program_id,
        accounts: solana_vault::accounts::WithdrawAccounts {
            user: ctx.payer.pubkey(),
            vault_state: ctx.vault_state_pda,
            vault_account: ctx.vault_account_pda,
            system_program: SYSTEM_PROGRAM_ID,
        }
        .to_account_metas(None),
        data: solana_vault::instruction::Withdraw { amount }.data(),
    };
    let message = Message::new(&[ix], Some(&ctx.payer.pubkey()));
    let blockhash = ctx.svm.latest_blockhash();
    let tx = Transaction::new(&[&ctx.payer], message, blockhash);
    ctx.svm.send_transaction(tx).unwrap();
}

fn close(ctx: &mut TestCtx) {
    let ix = Instruction {
        program_id: ctx.program_id,
        accounts: solana_vault::accounts::CloseAccounts {
            user: ctx.payer.pubkey(),
            vault_state: ctx.vault_state_pda,
            vault_account: ctx.vault_account_pda,
            system_program: SYSTEM_PROGRAM_ID,
        }
        .to_account_metas(None),
        data: solana_vault::instruction::Close {}.data(),
    };
    let message = Message::new(&[ix], Some(&ctx.payer.pubkey()));
    let blockhash = ctx.svm.latest_blockhash();
    let tx = Transaction::new(&[&ctx.payer], message, blockhash);
    ctx.svm.send_transaction(tx).unwrap();
}

#[test]
fn test_initialize() {
    let mut ctx = setup();
    initialize(&mut ctx);

    let vault_state_account = ctx.svm.get_account(&ctx.vault_state_pda).unwrap();
    let vault_state =
        solana_vault::VaultState::try_deserialize(&mut vault_state_account.data.as_ref()).unwrap();

    assert_eq!(vault_state.vault_bump, ctx.vault_bump);
    assert_eq!(vault_state.state_bump, ctx.state_bump);

    msg!("Initialize transaction, successful");
}

#[test]
fn test_deposit() {
    let mut ctx = setup();
    initialize(&mut ctx);

    let deposit_amount: u64 = 1_000_000_000;
    deposit(&mut ctx, deposit_amount);

    let vault_balance = ctx.svm.get_balance(&ctx.vault_account_pda).unwrap();
    assert_eq!(vault_balance, deposit_amount);

    msg!("Balance after deposit {}", vault_balance);
}

#[test]
fn test_withdraw() {
    let mut ctx = setup();
    initialize(&mut ctx);

    let deposit_amount: u64 = 1_000_000_000;
    let withdrawal_amount: u64 = 100_000_000;

    deposit(&mut ctx, deposit_amount);
    withdraw(&mut ctx, withdrawal_amount);

    let vault_balance = ctx.svm.get_balance(&ctx.vault_account_pda).unwrap();
    assert_eq!(vault_balance, deposit_amount - withdrawal_amount);

    msg!("Balance after withdrawal {}", vault_balance);
}

#[test]
fn test_close() {
    let mut ctx = setup();
    initialize(&mut ctx);

    let deposit_amount: u64 = 1_000_000_000;
    deposit(&mut ctx, deposit_amount);

    let user = ctx.payer.pubkey();
    let user_balance_before_close = ctx.svm.get_balance(&user.key()).unwrap();

    close(&mut ctx);

    assert!(ctx.svm.get_account(&ctx.vault_account_pda).is_none());
    assert!(ctx.svm.get_account(&ctx.vault_state_pda).is_none());

    let user_balance_after_close = ctx.svm.get_balance(&user.key()).unwrap();
    assert!(user_balance_after_close > user_balance_before_close);

    msg!("Balance before close {}", user_balance_before_close);
    msg!("Balance after close {}", user_balance_after_close);
}

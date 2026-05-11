use anchor_lang::InstructionData;
use anchor_lang::{ToAccountMetas, prelude::Pubkey};
use anchor_lang::solana_program::instruction::Instruction;
use litesvm::LiteSVM;
use solana_keypair::Keypair;
use solana_message::{AccountMeta, Message};
use solana_transaction::Transaction;
use solana_signer::Signer;

use crate::constants::*;

pub static PROGRAM_ID: Pubkey = crate::ID;

pub fn system_program_id() -> Pubkey {
    anchor_lang::system_program::ID
}

pub fn token_2022_program_id() -> Pubkey {
    // SPL Token 2022 program ID
    Pubkey::new_from_array(spl_token_2022::ID.to_bytes())
}

pub fn setup() -> (LiteSVM, Keypair) {
    let program_id = crate::id();
    let payer = Keypair::new();
    let mut svm = LiteSVM::new();
    let bytes = include_bytes!("../../../../target/sbpf-solana-solana/release/whitelist_transfer_hook_q2.so");
    svm.add_program(program_id, bytes).unwrap();

    svm.airdrop(&payer.pubkey(), 10_000_000_000).unwrap();

    (svm, payer)
}

pub fn send_ix(svm: &mut LiteSVM, ix: Instruction, payer: &Keypair, extra_signers: &[&Keypair]) {
    send_ixs(svm, &[ix], payer, extra_signers);
}

pub fn send_ixs(
    svm: &mut LiteSVM,
    ixs: &[Instruction],
    payer: &Keypair,
    extra_signers: &[&Keypair],
) {
    let mut signers: Vec<&Keypair> = vec![payer];
    signers.extend_from_slice(extra_signers);

    let message = Message::new(ixs, Some(&payer.pubkey()));
    let recent_blockhash = svm.latest_blockhash();
    let transaction = Transaction::new(&signers, message, recent_blockhash);
    svm.send_transaction(transaction).unwrap();
}

pub fn convert_account_metas(
    anchor_metas: Vec<anchor_lang::prelude::AccountMeta>,
) -> Vec<AccountMeta> {
    anchor_metas
        .into_iter()
        .map(|m| AccountMeta {
            pubkey: (m.pubkey),
            is_signer: m.is_signer,
            is_writable: m.is_writable,
        })
        .collect()
}

pub fn do_initialize_config(svm: &mut LiteSVM, admin: &Keypair) -> Pubkey {
    let admin_pk = admin.pubkey();
    let config_pda = Pubkey::find_program_address(&[CONFIG_SEED], &PROGRAM_ID).0;

    let acc = crate::accounts::InitializeConfig{
        admin:admin_pk,
        config:config_pda,
        system_program:system_program_id()
    }.to_account_metas(None);

    let ix = Instruction {
        program_id: PROGRAM_ID,
        accounts: convert_account_metas(acc),
        data: crate::instruction::InitializeConfig {}.data()
    };

    send_ix(svm, ix, admin, &[]);
    config_pda
}

pub fn do_add_to_whitelist(
    svm: &mut LiteSVM,
    admin: &Keypair,
    config_pda: &Pubkey,
    address: &Pubkey,
) -> Pubkey {
    let admin_pk = admin.pubkey();
    let whitelist_entry_pda = Pubkey::find_program_address(
        &[WHITELIST_ENTRY_SEED, address.as_ref()],
        &PROGRAM_ID,
    )
    .0;

    let acc = crate::accounts::AddToWhiteList {
        admin: admin_pk,
        config: *config_pda,
        whitelist_entry: whitelist_entry_pda,
        system_program: system_program_id(),
    }
    .to_account_metas(None);

    let ix = Instruction {
        program_id: PROGRAM_ID,
        accounts: convert_account_metas(acc),
        data: crate::instruction::AddToWhitelist { address: *address }.data(),
    };

    send_ix(svm, ix, admin, &[]);
    whitelist_entry_pda
}

pub fn do_remove_from_whitelist(
    svm: &mut LiteSVM,
    admin: &Keypair,
    config_pda: &Pubkey,
    address: &Pubkey,
) -> Pubkey {
    let admin_pk = admin.pubkey();
    let whitelist_entry_pda = Pubkey::find_program_address(
        &[WHITELIST_ENTRY_SEED, address.as_ref()],
        &PROGRAM_ID,
    )
    .0;

    let acc = crate::accounts::RemoveFromWhiteList {
        admin: admin_pk,
        config: *config_pda,
        whitelist_entry: whitelist_entry_pda,
        system_program: system_program_id(),
    }
    .to_account_metas(None);

    let ix = Instruction {
        program_id: PROGRAM_ID,
        accounts: convert_account_metas(acc),
        data: crate::instruction::RemoveFromWhitelist { address: *address }.data(),
    };

    send_ix(svm, ix, admin, &[]);
    whitelist_entry_pda
}

pub fn do_init_mint(svm: &mut LiteSVM, user: &Keypair, mint: &Keypair, decimals: u8) {
    let user_pk = user.pubkey();
    let mint_pk = mint.pubkey();

    let acc = crate::accounts::TokenFactory {
        user: user_pk,
        mint: mint_pk,
        system_program: system_program_id(),
        token_program: token_2022_program_id(),
    }
    .to_account_metas(None);

    let ix = Instruction {
        program_id: PROGRAM_ID,
        accounts: convert_account_metas(acc),
        data: crate::instruction::InitMint { decimals }.data(),
    };

    send_ix(svm, ix, user, &[mint]);
}

pub fn do_init_extra_account_meta_list(
    svm: &mut LiteSVM,
    payer: &Keypair,
    mint_pk: &Pubkey,
) -> Pubkey {
    let payer_pk = payer.pubkey();
    let extra_account_meta_list =
        Pubkey::find_program_address(&[EXTRA_ACCOUNT_METAS_SEED, mint_pk.as_ref()], &PROGRAM_ID).0;

    let acc = crate::accounts::InitializeExtraAccountMetaList {
        payer: payer_pk,
        extra_account_meta_list,
        mint: *mint_pk,
        system_program: system_program_id(),
    }
    .to_account_metas(None);

    let ix = Instruction {
        program_id: PROGRAM_ID,
        accounts: convert_account_metas(acc),
        data: crate::instruction::InitializeTransferHook {}.data(),
    };

    send_ix(svm, ix, payer, &[]);
    extra_account_meta_list
}

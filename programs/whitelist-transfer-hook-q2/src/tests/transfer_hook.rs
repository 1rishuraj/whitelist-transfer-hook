use anchor_lang::prelude::Pubkey;
use litesvm::LiteSVM;
use solana_keypair::Keypair;
use solana_signer::Signer;
use spl_associated_token_account::{
    get_associated_token_address_with_program_id, instruction::create_associated_token_account,
};
use spl_token_2022::instruction::{mint_to_checked, transfer_checked};
use spl_token_2022::extension::StateWithExtensions;
use spl_token_2022::state::Account as TokenAccount;

use super::helper::*;

#[test]
fn test_transfer_hook_whitelisted_user_can_transfer() {
    let (mut svm, payer) = setup();
    let admin = Keypair::new();
    let admin_pk = admin.pubkey();
    svm.airdrop(&admin_pk, 5_000_000_000).unwrap();

    let config_pda = do_initialize_config(&mut svm, &admin);

    let whitelisted_user = Keypair::new();
    let whitelisted_user_pk = whitelisted_user.pubkey();
    svm.airdrop(&whitelisted_user_pk, 5_000_000_000).unwrap();

    do_add_to_whitelist(&mut svm, &admin, &config_pda, &whitelisted_user_pk);

    let mint = Keypair::new();
    let mint_pk = mint.pubkey();
    do_init_mint(&mut svm, &payer, &mint, 9);

    do_init_extra_account_meta_list(&mut svm, &payer, &mint_pk);

    let source_account_pk = do_create_ata(&mut svm, &payer, &mint_pk, &whitelisted_user_pk);

    let dest_owner = Keypair::new();
    let dest_account_pk = do_create_ata(&mut svm, &payer, &mint_pk, &dest_owner.pubkey());

    do_mint_tokens(
        &mut svm,
        &payer,
        &mint,
        &source_account_pk,
        1_000_000_000,
        9,
    );

    do_transfer_tokens(
        &mut svm,
        &whitelisted_user,
        &source_account_pk,
        &dest_account_pk,
        &mint_pk,
        500_000_000,
        9,
    );

    
    let dest_account_data = svm.get_account(&dest_account_pk).unwrap();
    let dest_token = StateWithExtensions::<TokenAccount>::unpack(&dest_account_data.data).unwrap();
    assert_eq!(
        dest_token.base.amount, 500_000_000,
        "Transfer amount should be in destination"
    );
}

#[test]
#[should_panic(expected = "The program expected this account to be already initialized")]
fn test_transfer_hook_non_whitelisted_user_transfer_blocked() {
    let (mut svm, payer) = setup();
    let admin = Keypair::new();
    let admin_pk = admin.pubkey();
    svm.airdrop(&admin_pk, 5_000_000_000).unwrap();

    // let config_pda = do_initialize_config(&mut svm, &admin);

    let non_whitelisted_user = Keypair::new();
    let non_whitelisted_user_pk = non_whitelisted_user.pubkey();
    svm.airdrop(&non_whitelisted_user_pk, 5_000_000_000)
        .unwrap();

    let mint = Keypair::new();
    let mint_pk = mint.pubkey();
    do_init_mint(&mut svm, &payer, &mint, 9);

    do_init_extra_account_meta_list(&mut svm, &payer, &mint_pk);

    let source_account_pk = do_create_ata(&mut svm, &payer, &mint_pk, &non_whitelisted_user_pk);

    let dest_owner = Keypair::new();
    let dest_account_pk = do_create_ata(&mut svm, &payer, &mint_pk, &dest_owner.pubkey());

    do_mint_tokens(
        &mut svm,
        &payer,
        &mint,
        &source_account_pk,
        1_000_000_000,
        9,
    );

    do_transfer_tokens(
        &mut svm,
        &non_whitelisted_user,
        &source_account_pk,
        &dest_account_pk,
        &mint_pk,
        500_000_000,
        9,
    );
}

pub fn do_create_ata(svm: &mut LiteSVM, payer: &Keypair, mint: &Pubkey, owner: &Pubkey) -> Pubkey {
    let payer_pk = payer.pubkey();

    let ata_pk =
        get_associated_token_address_with_program_id(owner, mint, &token_2022_program_id());

    let create_ata_ix =
        create_associated_token_account(&payer_pk, owner, mint, &token_2022_program_id());

    send_ix(svm, create_ata_ix, payer, &[]);

    ata_pk
}

pub fn do_mint_tokens(
    svm: &mut LiteSVM,
    payer: &Keypair,
    mint: &Keypair,
    destination: &Pubkey,
    amount: u64,
    decimals: u8,
) {
    let payer_pk = payer.pubkey();
    let mint_pk = mint.pubkey();

    let mint_to_ix = mint_to_checked(
        &token_2022_program_id(),
        &mint_pk,
        destination,
        &payer_pk,
        &[],
        amount,
        decimals,
    )
    .unwrap();

    send_ix(svm, mint_to_ix, payer, &[]);
}

pub fn do_transfer_tokens(
    svm: &mut LiteSVM,
    owner: &Keypair,
    source: &Pubkey,
    destination: &Pubkey,
    mint: &Pubkey,
    amount: u64,
    decimals: u8,
) {
    let owner_pk = owner.pubkey();

    let mut transfer_ix = transfer_checked(
        &token_2022_program_id(),
        source,
        mint,
        destination,
        &owner_pk,
        &[],
        amount,
        decimals,
    )
    .unwrap();

    let extra_account_meta_list = Pubkey::find_program_address(
        &[crate::constants::EXTRA_ACCOUNT_METAS_SEED, mint.as_ref()],
        &crate::ID,
    )
    .0;
    transfer_ix.accounts.push(
        anchor_lang::solana_program::instruction::AccountMeta::new_readonly(
            extra_account_meta_list,
            false,
        ),
    );

    let whitelist_pda = Pubkey::find_program_address(
        &[crate::constants::WHITELIST_ENTRY_SEED, owner_pk.as_ref()],
        &crate::ID,
    )
    .0;
    transfer_ix.accounts.push(
        anchor_lang::solana_program::instruction::AccountMeta::new_readonly(whitelist_pda, false),
    );

    transfer_ix.accounts.push(
        anchor_lang::solana_program::instruction::AccountMeta::new_readonly(crate::ID, false),
    );

    send_ix(svm, transfer_ix, owner, &[]);
}

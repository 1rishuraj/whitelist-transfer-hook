use anchor_lang::AccountDeserialize;
use solana_keypair::Keypair;
use solana_signer::Signer;

use super::helper::*;

#[test]
fn test_add_to_whitelist() {
    let (mut svm, admin) = setup();
    let config_pda = do_initialize_config(&mut svm, &admin);

    let user = Keypair::new();
    let user_pk = user.pubkey();
    svm.airdrop(&user.pubkey(), 5_000_000_000).unwrap();

    let whitelist_entry_pda = do_add_to_whitelist(&mut svm, &admin, &config_pda, &user_pk);

    let whitelist_account = svm.get_account(&whitelist_entry_pda).unwrap();
    let whitelist_data =
        crate::state::Whitelist::try_deserialize(&mut whitelist_account.data.as_ref()).unwrap();

    assert_eq!(whitelist_data.address, user_pk);
}

#[test]
fn test_remove_from_whitelist() {
    let (mut svm, admin) = setup();
    let config_pda = do_initialize_config(&mut svm, &admin);

    let user = Keypair::new();
    let user_pk = user.pubkey();

    let whitelist_entry_pda = do_add_to_whitelist(&mut svm, &admin, &config_pda, &user_pk);

    let whitelist_account = svm.get_account(&whitelist_entry_pda);
    assert!(whitelist_account.is_some(), "Whitelist entry should exist before removal");

    do_remove_from_whitelist(&mut svm, &admin, &config_pda, &user_pk);

    let whitelist_account = svm.get_account(&whitelist_entry_pda);
    assert!(whitelist_account.is_none(), "Whitelist entry should be closed after removal");
}

use super::helper::*;
use solana_keypair::Keypair;
use solana_signer::Signer;

#[test]
fn test_init_extra_account_meta() {
    let (mut svm, payer) = setup();

    let mint = Keypair::new();
    let mint_pk = mint.pubkey();

    do_init_mint(&mut svm, &payer, &mint, 9);

    let extra_account_meta_list = do_init_extra_account_meta_list(&mut svm, &payer, &mint_pk);

    let account = svm.get_account(&extra_account_meta_list);
    assert!(account.is_some(), "Extra account meta list should exist");
}

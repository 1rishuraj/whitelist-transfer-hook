use anchor_lang::AccountDeserialize;
use solana_signer::Signer;

use super::helper::*;

#[test]
fn test_initialize_config() {
    let (mut svm, admin) = setup();

    let config_pda = do_initialize_config(&mut svm, &admin);

    let config_account = svm.get_account(&config_pda).unwrap();
    let config_data = crate::state::Config::try_deserialize(&mut config_account.data.as_ref()).unwrap();
    
    let admin_pk = admin.pubkey();
    assert_eq!(config_data.admin, admin_pk);
}

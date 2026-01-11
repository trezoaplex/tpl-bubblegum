mod tree_manager;
pub use tree_manager::*;

use trezoa_program::pubkey::Pubkey;
use trezoa_program_test::{ProgramTest, ProgramTestContext};
use trezoa_sdk::account::Account;

/// Asserts that a given error is a custom instruction error.
#[macro_export]
macro_rules! assert_custom_instruction_error {
    ($ix:expr, $error:expr, $matcher:pat) => {
        match $error {
            trezoa_program_test::BanksClientError::TransactionError(
                trezoa_sdk::transaction::TransactionError::InstructionError(
                    $ix,
                    trezoa_sdk::instruction::InstructionError::Custom(x),
                ),
            ) => match num_traits::FromPrimitive::from_i32(x as i32) {
                Some($matcher) => assert!(true),
                Some(other) => {
                    assert!(
                        false,
                        "Expected another custom instruction error than '{:#?}'",
                        other
                    )
                }
                None => assert!(false, "Expected custom instruction error"),
            },
            err => assert!(
                false,
                "Expected custom instruction error but got '{:#?}'",
                err
            ),
        };
    };
}

/// Setup a program test with the required programs.
pub fn create_program_test() -> ProgramTest {
    let mut program_test = ProgramTest::new("bubblegum", tpl_bubblegum::ID, None);
    // V1: TPL-based programs
    program_test.add_program("spl_account_compression", spl_account_compression::ID, None);
    program_test.add_program("spl_noop", spl_noop::ID, None);

    // V2: TPL-based programs
    program_test.add_program("tpl_account_compression", tpl_account_compression::ID, None);
    program_test.add_program("tpl_noop", tpl_noop::ID, None);
    program_test.add_program("tpl_core_program", tpl_core::ID, None);
    program_test
}

/// Looks up the account for a given pubkey.
pub async fn find_account(context: &mut ProgramTestContext, pubkey: &Pubkey) -> Option<Account> {
    context.banks_client.get_account(*pubkey).await.unwrap()
}

/// Returns the `Account` for a given pubkey.
pub async fn get_account(context: &mut ProgramTestContext, pubkey: &Pubkey) -> Account {
    context
        .banks_client
        .get_account(*pubkey)
        .await
        .unwrap()
        .expect("account not found")
}

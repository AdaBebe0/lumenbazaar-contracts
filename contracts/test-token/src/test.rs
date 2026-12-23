extern crate std;

use super::*;
use soroban_sdk::{
    testutils::{Address as _, Events as _},
    Address, Env,
};

mod conformance_harness {
    include!("conformance_test.rs");
}

#[test]
fn test_token_utility_is_registered_independently() {
    let env = Env::default();
    let contract_id = env.register(TestTokenContract, ());
    let client = TestTokenContractClient::new(&env, &contract_id);

    assert!(client.utility_only());
    assert_eq!(client.decimals(), 7);
    assert_eq!(client.symbol(), String::from_str(&env, "LBT"));
}

#[test]
fn initializes_admin_once() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(TestTokenContract, ());
    let client = TestTokenContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);

    client.initialize(&admin);

    assert_eq!(
        client.try_initialize(&admin),
        Err(Ok(TokenError::AlreadyInitialized))
    );
}

#[test]
fn mint_requires_admin_auth_and_updates_balance() {
    let env = Env::default();
    let contract_id = env.register(TestTokenContract, ());
    let client = TestTokenContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    let buyer = Address::generate(&env);

    env.as_contract(&contract_id, || {
        env.storage().instance().set(&DataKey::Admin, &admin);
    });

    assert!(client.try_mint(&buyer, &100).is_err());

    env.mock_all_auths();
    client.mint(&buyer, &100);

    assert_eq!(client.balance(&buyer), 100);
}

#[test]
fn transfer_requires_holder_auth_and_moves_balances() {
    let env = Env::default();
    let contract_id = env.register(TestTokenContract, ());
    let client = TestTokenContractClient::new(&env, &contract_id);
    let buyer = Address::generate(&env);
    let seller = Address::generate(&env);

    env.as_contract(&contract_id, || {
        write_balance(&env, &buyer, 100);
    });

    assert!(client.try_transfer(&buyer, &seller, &25).is_err());

    env.mock_all_auths();
    client.transfer(&buyer, &seller, &25);

    assert_eq!(client.balance(&buyer), 75);
    assert_eq!(client.balance(&seller), 25);
}

#[test]
fn rejects_invalid_amounts_and_insufficient_balance() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(TestTokenContract, ());
    let client = TestTokenContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    let buyer = Address::generate(&env);
    let seller = Address::generate(&env);

    client.initialize(&admin);

    assert_eq!(
        client.try_mint(&buyer, &0),
        Err(Ok(TokenError::InvalidAmount))
    );
    assert_eq!(
        client.try_transfer(&buyer, &seller, &1),
        Err(Ok(TokenError::InsufficientBalance))
    );
}

#[test]
fn default_initialization_applies_unbounded_test_ceiling() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(TestTokenContract, ());
    let client = TestTokenContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    let buyer = Address::generate(&env);

    client.initialize(&admin);

    assert_eq!(client.mint_ceiling(), DEFAULT_MINT_CEILING);
    assert_eq!(client.total_supply(), 0);

    // Legacy callers that only supply `admin` keep working unchanged.
    client.mint(&buyer, &100);
    assert_eq!(client.balance(&buyer), 100);
    assert_eq!(client.total_supply(), 100);
}

#[test]
fn mint_at_exact_ceiling_succeeds_and_any_excess_fails() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(TestTokenContract, ());
    let client = TestTokenContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    let buyer = Address::generate(&env);

    client.initialize_with_ceiling(&admin, &1000);

    // Minting up to the exact ceiling succeeds.
    client.mint(&buyer, &600);
    client.mint(&buyer, &400);
    assert_eq!(client.total_supply(), 1000);
    assert_eq!(client.balance(&buyer), 1000);

    // Any excess fails with MintCeilingExceeded.
    assert_eq!(
        client.try_mint(&buyer, &1),
        Err(Ok(TokenError::MintCeilingExceeded))
    );

    // A single mint larger than the remaining ceiling also fails.
    let other = Address::generate(&env);
    assert_eq!(
        client.try_mint(&other, &1001),
        Err(Ok(TokenError::MintCeilingExceeded))
    );
}

#[test]
fn failed_mint_leaves_supply_and_balances_unchanged() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(TestTokenContract, ());
    let client = TestTokenContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    let buyer = Address::generate(&env);
    let other = Address::generate(&env);

    client.initialize_with_ceiling(&admin, &100);
    client.mint(&buyer, &90);

    assert_eq!(
        client.try_mint(&buyer, &20),
        Err(Ok(TokenError::MintCeilingExceeded))
    );
    assert_eq!(
        client.try_mint(&other, &11),
        Err(Ok(TokenError::MintCeilingExceeded))
    );

    // Neither total supply nor any balance changed after the failed mints.
    assert_eq!(client.total_supply(), 90);
    assert_eq!(client.balance(&buyer), 90);
    assert_eq!(client.balance(&other), 0);

    // The remaining headroom is still available.
    client.mint(&other, &10);
    assert_eq!(client.total_supply(), 100);
    assert_eq!(client.balance(&other), 10);
}

#[test]
fn initialize_with_ceiling_rejects_non_positive_ceiling_and_is_immutable() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(TestTokenContract, ());
    let client = TestTokenContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);

    assert_eq!(
        client.try_initialize_with_ceiling(&admin, &0),
        Err(Ok(TokenError::InvalidAmount))
    );
    assert_eq!(
        client.try_initialize_with_ceiling(&admin, &-1),
        Err(Ok(TokenError::InvalidAmount))
    );

    client.initialize_with_ceiling(&admin, &500);
    assert_eq!(client.mint_ceiling(), 500);

    // The ceiling cannot be re-configured once initialization has happened.
    assert_eq!(
        client.try_initialize_with_ceiling(&admin, &1_000),
        Err(Ok(TokenError::AlreadyInitialized))
    );
    assert_eq!(client.mint_ceiling(), 500);
}

#[test]
fn ceiling_checks_use_checked_supply_accounting() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(TestTokenContract, ());
    let client = TestTokenContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    let buyer = Address::generate(&env);

    client.initialize_with_ceiling(&admin, &i128::MAX);
    client.mint(&buyer, &i128::MAX);

    // The next mint overflows supply accounting and fails closed.
    assert_eq!(
        client.try_mint(&buyer, &1),
        Err(Ok(TokenError::MintCeilingExceeded))
    );
    assert_eq!(client.total_supply(), i128::MAX);
    assert_eq!(client.balance(&buyer), i128::MAX);
}

#[test]
fn zero_and_boundary_token_amounts_regression() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(TestTokenContract, ());
    let client = TestTokenContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);

    // 1. Uninitialized mint
    assert_eq!(
        client.try_mint(&user1, &100),
        Err(Ok(TokenError::NotInitialized))
    );

    // 2. Boundary ceiling values in initialize_with_ceiling
    assert_eq!(
        client.try_initialize_with_ceiling(&admin, &0),
        Err(Ok(TokenError::InvalidAmount))
    );
    assert_eq!(
        client.try_initialize_with_ceiling(&admin, &-1),
        Err(Ok(TokenError::InvalidAmount))
    );
    assert_eq!(
        client.try_initialize_with_ceiling(&admin, &i128::MIN),
        Err(Ok(TokenError::InvalidAmount))
    );

    // Initialize with valid ceiling
    client.initialize_with_ceiling(&admin, &1_000);
    assert_eq!(client.mint_ceiling(), 1_000);
    assert_eq!(client.total_supply(), 0);

    // 3. Double initialize fails
    assert_eq!(
        client.try_initialize(&admin),
        Err(Ok(TokenError::AlreadyInitialized))
    );
    assert_eq!(
        client.try_initialize_with_ceiling(&admin, &500),
        Err(Ok(TokenError::AlreadyInitialized))
    );

    // 4. Zero and negative mint amounts
    assert_eq!(
        client.try_mint(&user1, &0),
        Err(Ok(TokenError::InvalidAmount))
    );
    assert_eq!(
        client.try_mint(&user1, &-1),
        Err(Ok(TokenError::InvalidAmount))
    );
    assert_eq!(
        client.try_mint(&user1, &i128::MIN),
        Err(Ok(TokenError::InvalidAmount))
    );
    assert_eq!(client.total_supply(), 0);
    assert_eq!(client.balance(&user1), 0);

    // Mint valid amount
    client.mint(&user1, &500);
    assert_eq!(client.total_supply(), 500);
    assert_eq!(client.balance(&user1), 500);

    // 5. Zero and negative transfer amounts
    assert_eq!(
        client.try_transfer(&user1, &user2, &0),
        Err(Ok(TokenError::InvalidAmount))
    );
    assert_eq!(
        client.try_transfer(&user1, &user2, &-1),
        Err(Ok(TokenError::InvalidAmount))
    );
    assert_eq!(
        client.try_transfer(&user1, &user2, &i128::MIN),
        Err(Ok(TokenError::InvalidAmount))
    );
    assert_eq!(client.balance(&user1), 500);
    assert_eq!(client.balance(&user2), 0);

    // 6. Insufficient balance transfer
    assert_eq!(
        client.try_transfer(&user1, &user2, &501),
        Err(Ok(TokenError::InsufficientBalance))
    );
    assert_eq!(client.balance(&user1), 500);
    assert_eq!(client.balance(&user2), 0);

    // 7. Querying balance for fresh address returns 0 without panic
    let unused = Address::generate(&env);
    assert_eq!(client.balance(&unused), 0);

    // 8. Public read-only methods run without panic
    assert_eq!(client.decimals(), 7);
    assert_eq!(client.symbol(), String::from_str(&env, "LBT"));
    assert_eq!(
        client.name(),
        String::from_str(&env, "LumenBazaar Test Token")
    );
    assert!(client.utility_only());
}

#[test]
fn decimal_mutation_is_rejected_for_every_value_and_on_repeat() {
    let env = Env::default();
    let contract_id = env.register(TestTokenContract, ());
    let client = TestTokenContractClient::new(&env, &contract_id);

    // No initialization and no mocked authorization: rejection is unconditional.
    for requested in [0, 6, TEST_TOKEN_DECIMALS, 8, 38, 39, u32::MAX] {
        for _ in 0..2 {
            assert_eq!(
                client.try_set_decimals(&requested),
                Err(Ok(TokenError::InvalidAmount.into()))
            );
            assert!(env.events().all().events().is_empty());
            assert!(env.auths().is_empty());
        }
        assert_eq!(client.decimals(), TEST_TOKEN_DECIMALS);
    }
}

#[test]
fn rejected_decimal_mutation_preserves_supply_and_transfers() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(TestTokenContract, ());
    let client = TestTokenContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    let buyer = Address::generate(&env);
    let seller = Address::generate(&env);

    client.initialize_with_ceiling(&admin, &1_000);
    client.mint(&buyer, &100);

    assert_eq!(
        client.try_set_decimals(&18),
        Err(Ok(TokenError::InvalidAmount.into()))
    );

    assert_eq!(client.total_supply(), 100);
    assert_eq!(client.mint_ceiling(), 1_000);
    assert_eq!(client.balance(&buyer), 100);
    client.transfer(&buyer, &seller, &40);
    assert_eq!(client.balance(&buyer), 60);
    assert_eq!(client.balance(&seller), 40);
}

#[cfg(feature = "testutils")]
#[test]
fn decimal_variants_reject_mutation_and_reinitialization() {
    use crate::decimal_matrix::{
        DecimalVariantTokenContract, DecimalVariantTokenContractClient, MatrixTokenError,
        DECIMAL_MATRIX, MAX_TOKEN_DECIMALS,
    };

    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let holder = Address::generate(&env);

    let id = env.register(DecimalVariantTokenContract, ());
    let client = DecimalVariantTokenContractClient::new(&env, &id);
    assert_eq!(
        client.try_initialize(&admin, &(MAX_TOKEN_DECIMALS + 1)),
        Err(Ok(MatrixTokenError::InvalidAmount))
    );

    for &(_, decimals) in DECIMAL_MATRIX {
        let id = env.register(DecimalVariantTokenContract, ());
        let client = DecimalVariantTokenContractClient::new(&env, &id);
        client.initialize(&admin, &decimals);
        client.mint(&holder, &5);

        for requested in [decimals, MAX_TOKEN_DECIMALS - decimals, u32::MAX] {
            assert_eq!(
                client.try_set_decimals(&requested),
                Err(Ok(MatrixTokenError::DecimalsImmutable))
            );
            assert_eq!(
                client.try_initialize(&admin, &requested),
                Err(Ok(MatrixTokenError::AlreadyInitialized))
            );
        }
        assert_eq!(client.decimals(), decimals);
        assert_eq!(client.balance(&holder), 5);
    }
}

fn revocation_fixture() -> (Env, Address, TestTokenContractClient<'static>, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(TestTokenContract, ());
    let client = TestTokenContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize_with_ceiling(&admin, &1_000);
    (env, contract_id, client, admin)
}

fn event_count(env: &Env, contract_id: &Address) -> usize {
    env.events()
        .all()
        .filter_by_contract(contract_id)
        .events()
        .len()
}

#[test]
fn accounts_are_authorized_by_default() {
    let (env, _id, client, _admin) = revocation_fixture();
    assert!(client.is_authorized(&Address::generate(&env)));
}

#[test]
fn revoked_account_cannot_send_receive_or_be_minted_to() {
    let (env, _id, client, _admin) = revocation_fixture();
    let holder = Address::generate(&env);
    let peer = Address::generate(&env);
    client.mint(&holder, &100);
    client.mint(&peer, &50);

    assert!(client.revoke_authorization(&holder));
    assert!(!client.is_authorized(&holder));

    assert_eq!(
        client.try_transfer(&holder, &peer, &10),
        Err(Ok(TokenError::AccountNotAuthorized))
    );
    assert_eq!(
        client.try_transfer(&peer, &holder, &10),
        Err(Ok(TokenError::AccountNotAuthorized))
    );
    assert_eq!(
        client.try_mint(&holder, &10),
        Err(Ok(TokenError::AccountNotAuthorized))
    );

    // Rejected operations leave balances and supply untouched.
    assert_eq!(client.balance(&holder), 100);
    assert_eq!(client.balance(&peer), 50);
    assert_eq!(client.total_supply(), 150);

    // Unrelated accounts keep working.
    let other = Address::generate(&env);
    client.transfer(&peer, &other, &25);
    assert_eq!(client.balance(&other), 25);
}

#[test]
fn revocation_does_not_move_balances_or_supply() {
    let (env, _id, client, _admin) = revocation_fixture();
    let holder = Address::generate(&env);
    client.mint(&holder, &300);

    client.revoke_authorization(&holder);
    assert_eq!(client.balance(&holder), 300);
    assert_eq!(client.total_supply(), 300);
}

#[test]
fn restore_reenables_transfers_and_mints() {
    let (env, _id, client, _admin) = revocation_fixture();
    let holder = Address::generate(&env);
    let peer = Address::generate(&env);
    client.mint(&holder, &100);

    client.revoke_authorization(&holder);
    assert!(client.restore_authorization(&holder));
    assert!(client.is_authorized(&holder));

    client.transfer(&holder, &peer, &40);
    client.mint(&holder, &5);
    assert_eq!(client.balance(&holder), 65);
    assert_eq!(client.balance(&peer), 40);
    assert_eq!(client.total_supply(), 105);
}

#[test]
fn repeated_revoke_and_restore_are_deterministic_noops() {
    let (env, id, client, _admin) = revocation_fixture();
    let holder = Address::generate(&env);

    assert!(client.revoke_authorization(&holder));
    assert!(!client.revoke_authorization(&holder));
    assert!(!client.is_authorized(&holder));

    assert!(client.restore_authorization(&holder));
    assert!(!client.restore_authorization(&holder));
    assert!(client.is_authorized(&holder));

    // Restoring a never-revoked account is a no-op that does not authorize anything new.
    let fresh = Address::generate(&env);
    assert!(!client.restore_authorization(&fresh));
    assert!(client.is_authorized(&fresh));

    // A state change emits exactly one event; a repeated call emits none.
    client.revoke_authorization(&fresh);
    assert_eq!(event_count(&env, &id), 1);
    client.revoke_authorization(&fresh);
    assert_eq!(event_count(&env, &id), 0);
}

#[test]
fn revoke_and_restore_require_admin_auth() {
    // No mocked auth: the stored admin must authorize every call.
    let env = Env::default();
    let contract_id = env.register(TestTokenContract, ());
    let client = TestTokenContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    let account = Address::generate(&env);
    env.as_contract(&contract_id, || {
        env.storage().instance().set(&DataKey::Admin, &admin);
    });

    assert!(client.try_revoke_authorization(&account).is_err());
    assert!(client.try_restore_authorization(&account).is_err());
    assert!(client.is_authorized(&account));
}

#[test]
fn revoke_before_initialization_fails_closed() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(TestTokenContract, ());
    let client = TestTokenContractClient::new(&env, &contract_id);
    let account = Address::generate(&env);

    assert_eq!(
        client.try_revoke_authorization(&account),
        Err(Ok(TokenError::NotInitialized))
    );
    assert_eq!(
        client.try_restore_authorization(&account),
        Err(Ok(TokenError::NotInitialized))
    );
}

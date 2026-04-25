#![cfg(test)]
use super::*;
use soroban_sdk::{Env, BytesN, Address};

#[test]
fn test_happy_path_enrollment() {
    let env = Env::default();
    let contract_id = env.register_contract(None, EnrollXpress);
    let client = EnrollXpressClient::new(&env, &contract_id);

    let id = BytesN::from_array(&env, &[1; 32]);
    let wallet = Address::random(&env);

    client.register_student(&id, &wallet);
    client.enroll(&id, &1000);

    assert!(client.verify_enrollment(&id));
}

#[test]
#[should_panic(expected = "Student already registered")]
fn test_duplicate_registration() {
    let env = Env::default();
    let contract_id = env.register_contract(None, EnrollXpress);
    let client = EnrollXpressClient::new(&env, &contract_id);

    let id = BytesN::from_array(&env, &[2; 32]);
    let wallet = Address::random(&env);

    client.register_student(&id, &wallet);
    client.register_student(&id, &wallet); // should fail
}

#[test]
fn test_state_verification() {
    let env = Env::default();
    let contract_id = env.register_contract(None, EnrollXpress);
    let client = EnrollXpressClient::new(&env, &contract_id);

    let id = BytesN::from_array(&env, &[3; 32]);
    let wallet = Address::random(&env);

    client.register_student(&id, &wallet);

    let enrolled = client.verify_enrollment(&id);
    assert_eq!(enrolled, false);
}

#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Symbol, BytesN};

#[contracttype]
#[derive(Clone)]
pub struct Student {
    pub id_hash: BytesN<32>,
    pub wallet: Address,
    pub enrolled: bool,
}

#[contract]
pub struct EnrollXpress;

#[contractimpl]
impl EnrollXpress {

    // Register student ID and wallet
    pub fn register_student(env: Env, id_hash: BytesN<32>, wallet: Address) {
        if env.storage().instance().has(&id_hash) {
            panic!("Student already registered");
        }

        let student = Student {
            id_hash: id_hash.clone(),
            wallet,
            enrolled: false,
        };

        env.storage().instance().set(&id_hash, &student);
    }

    // Enroll student and simulate payment
    pub fn enroll(env: Env, id_hash: BytesN<32>, amount: i128) {
        let mut student: Student = env
            .storage()
            .instance()
            .get(&id_hash)
            .expect("Student not found");

        if student.enrolled {
            panic!("Already enrolled");
        }

        // Simulated XLM transfer (real implementation would use token interface)
        let event = Symbol::short("payment");
        env.events().publish((event,), amount);

        student.enrolled = true;
        env.storage().instance().set(&id_hash, &student);

        let enroll_event = Symbol::short("enrolled");
        env.events().publish((enroll_event,), id_hash);
    }

    // Verify enrollment status
    pub fn verify_enrollment(env: Env, id_hash: BytesN<32>) -> bool {
        let student: Student = env
            .storage()
            .instance()
            .get(&id_hash)
            .expect("Student not found");

        student.enrolled
    }
}

mod test;

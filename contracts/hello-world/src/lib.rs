#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, log, symbol_short, Address, Env, String, Symbol,
};

// Tutoring session structure
#[contracttype]
#[derive(Clone)]
pub struct TutoringSession {
    pub session_id: u64,
    pub student: Address,
    pub tutor: Address,
    pub subject: String,
    pub amount: i128,
    pub is_verified: bool,
    pub is_paid: bool,
    pub scheduled_time: u64,
    pub completion_time: u64,
}

// Platform statistics
#[contracttype]
#[derive(Clone)]
pub struct PlatformStats {
    pub total_sessions: u64,
    pub verified_sessions: u64,
    pub completed_payments: u64,
    pub total_amount_paid: i128,
}

// Storage keys
const SESSION_COUNT: Symbol = symbol_short!("SES_CNT");
const STATS: Symbol = symbol_short!("STATS");

// Mapping session_id to TutoringSession
#[contracttype]
pub enum SessionBook {
    Session(u64),
}

#[contract]
pub struct TutorPayCircle;

#[contractimpl]
impl TutorPayCircle {
    
    // Book a tutoring session
    pub fn book_session(
        env: Env,
        student: Address,
        tutor: Address,
        subject: String,
        amount: i128,
    ) -> u64 {
        // Verify student is calling this function
        student.require_auth();

        // Validate amount
        if amount <= 0 {
            panic!("Payment amount must be greater than zero");
        }

        // Get and increment session counter
        let mut session_count: u64 = env.storage().instance().get(&SESSION_COUNT).unwrap_or(0);
        session_count += 1;

        // Get current timestamp
        let time = env.ledger().timestamp();

        // Create tutoring session record
        let session = TutoringSession {
            session_id: session_count,
            student: student.clone(),
            tutor: tutor.clone(),
            subject,
            amount,
            is_verified: false,
            is_paid: false,
            scheduled_time: time,
            completion_time: 0,
        };

        // Update platform statistics
        let mut stats = Self::get_platform_stats(env.clone());
        stats.total_sessions += 1;

        // Store session data
        env.storage()
            .instance()
            .set(&SessionBook::Session(session_count), &session);
        env.storage().instance().set(&STATS, &stats);
        env.storage().instance().set(&SESSION_COUNT, &session_count);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Tutoring session booked with ID: {}", session_count);
        session_count
    }

    // Verify session completion (tutor confirms session completed)
    pub fn verify_session(env: Env, tutor: Address, session_id: u64) {
        // Verify tutor is calling this function
        tutor.require_auth();

        // Get session record
        let mut session = Self::get_session(env.clone(), session_id);

        if session.session_id == 0 {
            panic!("Session not found");
        }

        // Verify caller is the assigned tutor
        if session.tutor != tutor {
            panic!("Only assigned tutor can verify this session");
        }

        if session.is_verified {
            panic!("Session already verified");
        }

        if session.is_paid {
            panic!("Session already paid");
        }

        // Mark as verified and record completion time
        session.is_verified = true;
        session.completion_time = env.ledger().timestamp();

        // Update statistics
        let mut stats = Self::get_platform_stats(env.clone());
        stats.verified_sessions += 1;

        // Store updated data
        env.storage()
            .instance()
            .set(&SessionBook::Session(session_id), &session);
        env.storage().instance().set(&STATS, &stats);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Session ID: {} has been verified", session_id);
    }

    // Release payment to tutor (automated after verification)
    pub fn release_payment(env: Env, student: Address, session_id: u64) {
        // Verify student is calling this function
        student.require_auth();

        // Get session record
        let mut session = Self::get_session(env.clone(), session_id);

        if session.session_id == 0 {
            panic!("Session not found");
        }

        // Verify caller is the student who booked
        if session.student != student {
            panic!("Only the student who booked can release payment");
        }

        if !session.is_verified {
            panic!("Session must be verified before payment release");
        }

        if session.is_paid {
            panic!("Payment already released");
        }

        // Mark as paid
        session.is_paid = true;

        // Update platform statistics
        let mut stats = Self::get_platform_stats(env.clone());
        stats.completed_payments += 1;
        stats.total_amount_paid += session.amount;

        // Store updated data
        env.storage()
            .instance()
            .set(&SessionBook::Session(session_id), &session);
        env.storage().instance().set(&STATS, &stats);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(
            &env,
            "Payment of {} released to tutor for session ID: {}",
            session.amount,
            session_id
        );
    }

    // View session details by ID
    pub fn get_session(env: Env, session_id: u64) -> TutoringSession {
        let key = SessionBook::Session(session_id);

        env.storage()
            .instance()
            .get(&key)
            .unwrap_or(TutoringSession {
                session_id: 0,
                student: Address::from_string(&String::from_str(
                    &env,
                    "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF",
                )),
                tutor: Address::from_string(&String::from_str(
                    &env,
                    "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF",
                )),
                subject: String::from_str(&env, "Not_Found"),
                amount: 0,
                is_verified: false,
                is_paid: false,
                scheduled_time: 0,
                completion_time: 0,
            })
    }

    // View platform statistics
    pub fn get_platform_stats(env: Env) -> PlatformStats {
        env.storage()
            .instance()
            .get(&STATS)
            .unwrap_or(PlatformStats {
                total_sessions: 0,
                verified_sessions: 0,
                completed_payments: 0,
                total_amount_paid: 0,
            })
    }
}

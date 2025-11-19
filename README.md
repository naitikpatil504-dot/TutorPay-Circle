# TutorPay Circle

## Project Title

**TutorPay Circle**

## Project Description

TutorPay Circle is a decentralized tutoring payment platform built on the Stellar blockchain using Soroban SDK. It provides a smart contract-based automated payment release system for verified tutoring sessions. The platform eliminates payment disputes by ensuring tutors receive compensation only after session completion verification, while students are protected from payment loss for incomplete sessions. This creates a trustless environment where both parties can engage confidently in educational services.

## Project Vision

Our vision is to transform the tutoring industry by creating a transparent, automated, and fair payment ecosystem. TutorPay Circle aims to:

- **Empower Educators**: Ensure tutors receive guaranteed payment for their time and expertise
- **Protect Students**: Safeguard student payments until session completion is verified
- **Build Trust**: Eliminate payment disputes through blockchain-based verification
- **Enable Global Education**: Connect students and tutors worldwide without payment barriers
- **Promote Accessibility**: Make quality tutoring services accessible through transparent pricing
- **Foster Accountability**: Create a system where both parties are accountable for their commitments
- **Democratize Learning**: Remove financial friction from the education process

## Key Features

### 1. **Book Tutoring Session**

- **Student-Initiated Booking**: Students can book tutoring sessions by specifying tutor, subject, and payment amount
- **Secure Fund Locking**: Payment amount is recorded and locked in the contract
- **Unique Session IDs**: Each session receives a unique identifier for tracking
- **Timestamp Recording**: Booking time is automatically recorded for reference
- **Multi-Subject Support**: Students can book sessions for any subject
- **Authentication Required**: Student address verification ensures only authorized bookings
- **Flexible Pricing**: Students and tutors agree on payment amounts per session

### 2. **Verify Session Completion**

- **Tutor Verification**: Only the assigned tutor can verify session completion
- **Completion Timestamp**: Automatic recording of when the session was completed
- **Single Verification**: Prevents duplicate verifications for the same session
- **Pre-Payment Check**: Ensures verification happens before payment release
- **Statistics Update**: Automatically updates platform-wide verified session count
- **Audit Trail**: Creates immutable proof of session completion
- **Trust Mechanism**: Builds reputation through verified completion history

### 3. **Release Payment**

- **Student Confirmation**: Students release payment after confirming satisfaction
- **Automated Processing**: Smart contract automatically processes payment to tutor
- **Verification Required**: Payment only releases after tutor verification
- **Duplicate Prevention**: Ensures payment is released only once per session
- **Statistics Tracking**: Updates total platform payments and amounts
- **Transparent Transactions**: All payment releases recorded on blockchain
- **Fair Compensation**: Tutors receive agreed-upon amounts instantly

### 4. **View Session Details**

- **Complete Transparency**: Anyone can query session information using session ID
- **Real-Time Status**: Check if session is verified, paid, or pending
- **Student & Tutor Info**: View participant addresses for accountability
- **Payment Information**: See agreed-upon amounts and payment status
- **Timeline Tracking**: Access scheduling and completion timestamps
- **Subject Verification**: Confirm the subject of tutoring provided
- **Dispute Resolution**: Immutable records help resolve any conflicts

### 5. **Platform Statistics**

- **Total Sessions**: Track overall platform activity and growth
- **Verified Sessions**: Monitor quality through verification rates
- **Completed Payments**: See successful transaction completion rates
- **Total Amount Paid**: Aggregate financial activity on the platform
- **Performance Metrics**: Evaluate platform health and user engagement
- **Transparency Dashboard**: Public statistics build trust in the platform

## Contract Details
- Contract Address: CAK3DO5ZYZPUWL3XPBFZRUTYGX3UIAZOBJN633ZOSXPXHPCDUH47SLP3
![alt text](image.png)

## Future Scope

### Short-term Enhancements (3-6 months)

1. **Rating & Review System**

   - Student reviews for tutors after session completion
   - Tutor ratings to build reputation scores
   - Review history accessible via blockchain
   - Weighted ratings based on session count

2. **Dispute Resolution Mechanism**

   - Arbitrator role for handling conflicts
   - Evidence submission (session notes, recordings)
   - Partial refund capabilities
   - Time-based automatic resolution

3. **Session Cancellation**

   - Cancellation by student with refund (before verification)
   - Tutor cancellation with rescheduling options
   - Cancellation fees for last-minute cancellations
   - Automated refund processing

4. **Multi-Session Packages**
   - Bulk session bookings at discounted rates
   - Subscription-based tutoring plans
   - Milestone-based payment releases
   - Loyalty rewards for regular students

### Medium-term Vision (6-12 months)

1. **Advanced Scheduling**

   - Calendar integration for session planning
   - Recurring session scheduling
   - Timezone-aware booking system
   - Reminder notifications via smart contracts

2. **Payment Flexibility**

   - Multiple payment token support (not just XLM)
   - Installment payment options
   - Dynamic pricing based on demand
   - Scholarship funds for underprivileged students

3. **Quality Assurance**

   - Mandatory verification requirements for new tutors
   - Background check integration
   - Subject matter expertise validation
   - Continuous performance monitoring

4. **Enhanced Analytics**
   - Student progress tracking across sessions
   - Tutor performance analytics dashboard
   - Subject-wise popularity metrics
   - Peak usage time analysis

### Long-term Vision (1-2+ years)

1. **AI-Powered Features**

   - Smart tutor-student matching algorithms
   - Personalized learning path recommendations
   - Automated session quality assessment
   - Predictive pricing optimization

2. **Institutional Integration**

   - Partnership with schools and universities
   - Bulk licensing for educational institutions
   - Integration with learning management systems (LMS)
   - Official transcript generation from verified sessions

3. **Ecosystem Expansion**

   - Mobile applications (iOS/Android)
   - Video conferencing integration
   - Digital whiteboard tools
   - Study material sharing capabilities
   - Live session recording and archiving

4. **Decentralized Governance**

   - Community voting on platform features
   - Tutor council for policy decisions
   - Student representatives in governance
   - Token-based incentive system

5. **Global Scalability**

   - Multi-language support
   - Regional compliance (GDPR, educational regulations)
   - Cross-chain bridge for other blockchains
   - Localized payment methods integration

6. **Advanced Financial Features**
   - Tutor income verification for loans
   - Staking mechanisms for premium features
   - Insurance pool for session disputes
   - Tutor pension/retirement fund options

---

## Technical Details

### Smart Contract Functions

| Function             | Parameters                      | Description                       |
| -------------------- | ------------------------------- | --------------------------------- |
| `book_session`       | student, tutor, subject, amount | Books a new tutoring session      |
| `verify_session`     | tutor, session_id               | Tutor verifies session completion |
| `release_payment`    | student, session_id             | Student releases payment to tutor |
| `get_session`        | session_id                      | Retrieves session details         |
| `get_platform_stats` | -                               | Returns platform statistics       |

### Data Structures

**TutoringSession Structure:**

- `session_id`: Unique session identifier
- `student`: Student's blockchain address
- `tutor`: Tutor's blockchain address
- `subject`: Subject being tutored
- `amount`: Payment amount in stroops
- `is_verified`: Verification status by tutor
- `is_paid`: Payment release status
- `scheduled_time`: Session booking timestamp
- `completion_time`: Session completion timestamp

**PlatformStats Structure:**

- `total_sessions`: Total sessions booked
- `verified_sessions`: Total verified completions
- `completed_payments`: Total successful payments
- `total_amount_paid`: Aggregate payment volume

### Security Features

- **Address Authentication**: All transactions require proper authorization
- **State Validation**: Multi-layer checks prevent invalid state transitions
- **Single Verification**: Prevents double-verification exploits
- **Payment Locks**: Funds secured until proper verification flow
- **Immutable Records**: All transactions permanently stored on Stellar blockchain
- **Role-Based Access**: Only authorized parties can perform specific actions

### Payment Flow

```
1. Student books session → Funds locked in contract
2. Tutor conducts session
3. Tutor verifies completion → Session marked verified
4. Student confirms satisfaction → Payment released to tutor
```

---

## Getting Started

### Prerequisites

- Rust programming language (latest stable)
- Soroban SDK
- Stellar CLI tools
- Stellar account with testnet/mainnet tokens

### Installation

```bash
# Install Stellar CLI
cargo install --locked stellar-cli

# Clone repository
git clone <repository-url>
cd tutorpay-circle
```

### Build Instructions

```bash
# Build the smart contract
stellar contract build
```

### Testing

```bash
# Run unit tests
cargo test
```

### Deployment

```bash
# Deploy to Stellar testnet
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/tutorpay.wasm \
  --network testnet
```

---

## Usage Example

### Booking a Session

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  -- book_session \
  --student <STUDENT_ADDRESS> \
  --tutor <TUTOR_ADDRESS> \
  --subject "Mathematics" \
  --amount 1000000
```

### Verifying Completion

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  -- verify_session \
  --tutor <TUTOR_ADDRESS> \
  --session_id 1
```

### Releasing Payment

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  -- release_payment \
  --student <STUDENT_ADDRESS> \
  --session_id 1
```

---

## Benefits for Stakeholders

### For Students

- ✅ Payment protection until session completion
- ✅ Transparent pricing and payment records
- ✅ Quality assurance through verification system
- ✅ Easy dispute resolution with immutable records

### For Tutors

- ✅ Guaranteed payment for completed sessions
- ✅ No payment disputes or chargebacks
- ✅ Build verifiable reputation on blockchain
- ✅ Global reach without payment barriers

### For the Platform

- ✅ Automated payment processing
- ✅ Reduced operational overhead
- ✅ Built-in trust mechanism
- ✅ Scalable architecture

---

## Contributing

We welcome contributions from the community! Please feel free to submit pull requests, report issues, or suggest new features.

## License

This project is open-source and available under the MIT License.

## Support & Community

- Documentation: [Link to docs]
- Discord Community: [Link to Discord]
- Email Support: support@tutorpaycircle.com

---

## Acknowledgments

Built with ❤️ using Stellar blockchain and Soroban smart contracts.

---

_TutorPay Circle - Empowering Education Through Blockchain_

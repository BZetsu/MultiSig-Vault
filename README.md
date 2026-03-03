# Multisig Vault (Anchor 0.32)

A Solana program (built with Anchor 0.32) that acts as a **multi-signature vault** for SOL. The vault holds lamports in a program-derived account (PDA) that only the program can sign for; no single key can move funds on its own.

**Deposits:** Anyone can send SOL into the vault. There are no approval gates on deposits.

**Withdrawals:** A withdrawal is a two-step, gated process:

1. **Proposal and approvals** – An authorized signer creates a *withdrawal proposal* (destination address and amount). Other authorized signers then *approve* that proposal. The vault is configured at creation with a list of up to 5 signers and a *threshold* (e.g. 2 of 3); only proposals that collect at least that many approvals can move on.

2. **Execution** – Once enough approvals are in place, anyone can call *execute withdrawal*, but the program will only transfer SOL if **all** of the following are true at execution time:
   - The proposal has not already been executed (no replay).
   - The number of approvals on the proposal is at least the vault’s threshold (multi-sig requirement).
   - The caller supplies the **correct TOTP code** stored on the vault (a simple on-chain 2FA check; the code rotates after each successful withdrawal).
   - The withdrawal does not exceed the vault’s **24-hour spend limit** (a rolling window is enforced: only so much SOL can leave the vault per 24-hour period).

So: funds leave the vault only when **enough signers have approved** a specific withdrawal, **the correct TOTP is provided**, and **the 24-hour cap is respected**. The rest of this README describes the PDAs, instructions, and how to run tests and deploy to devnet.

---

## PDAs

- **VaultState** – `[b"vault", creator]`
  - `creator`, `signers` (max 5), `threshold`
  - `totp_code`
  - `spend_limit`, `spent_in_window`, `window_start`
  - `release_nonce`, `proposal_count`
  - `bump`, `authority_bump`

- **ProposalState** – `[b"proposal", vault, proposal_id]`
  - `vault`, `proposer`, `destination`, `amount`
  - `approvals`
  - `executed`
  - `proposal_id`, `bump`

- **ProgramAuthority** – `[b"authority", vault]`
  - System-owned account (no data) that holds the SOL.

---

## Instructions (short)

- `initialize_vault(signers, threshold, spend_limit, initial_totp)`  
  Set up the vault: signers, threshold, spend limit, initial TOTP, and authority PDA.

- `deposit(amount)`  
  Anyone can send SOL into the vault’s authority PDA. Checks `amount > 0`.

- `create_proposal(destination, amount)`  
  Only a signer can call. Creates a `ProposalState`, auto‑adds proposer to `approvals`. Checks signer, `amount > 0`, and `amount <= spend_limit`.

- `approve_proposal()`  
  Only a signer can call. Adds caller to `proposal.approvals`. Fails if already approved or proposal executed.

- `execute_withdrawal(totp_code)`  
  Checks, in order:
  1. Proposal not executed  
  2. `approvals.len() >= threshold`  
  3. `totp_code == vault.totp_code`  
  4. 24h window reset and spend tracking  
  5. `spent_in_window + amount <= spend_limit`  

  If all pass, transfers lamports from authority PDA to `destination`, sets `executed = true`, updates `spent_in_window` and `release_nonce`, and rotates TOTP:  
  `totp_code = release_nonce * 7 + 111111`.

---

## Errors

- `NotAuthorizedSigner`
- `AlreadyApproved`
- `InsufficientApprovals`
- `Invalid2FACode`
- `SpendLimitExceeded`
- `ProposalAlreadyExecuted`
- `InvalidThreshold`
- `InvalidAmount`

---

## Tests

All tests are in `tests/multisig-vault.ts` and run with:

```bash
cd multisig-vault
anchor test
```

They cover:

- Deposit 3 SOL into the vault.
- Create a proposal and collect 2 approvals.
- Execute withdrawal with the **correct** TOTP.
- Check TOTP rotation (`release_nonce == 1`, `totp_code == 111118`).
- Execute withdrawal with a **wrong** TOTP and see it fail.

### Test screenshot

![All tests passing](Screenshot%202026-03-03%20223001.png)

---

## Devnet

- **Program ID:** `6p7fCjYTpz1V9HeyRzN2Z9CpDK6zaUPGwDHHQK1KQ4hL`

Deployed with:

```bash
cd multisig-vault
anchor build
anchor deploy --provider.cluster devnet
```


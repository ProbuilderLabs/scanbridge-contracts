import {Config, Case, Offer, Urgency, ContractEvent} from './types.js';
import {Spec, AssembledTransaction, Client as ContractClient, ClientOptions as ContractClientOptions, MethodOptions, ExternalExecutableRef} from '@stellar/stellar-sdk/contract';
import {Address, xdr} from '@stellar/stellar-sdk';

export interface Client {
  /**
   * A reader takes the case. They must be eligible for its modality and
   * jurisdiction right now, and on the shortlist while one is live. The
   * report clock starts here.
   */
  claim(args: { reader: string | Address; case_id: bigint }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  /**
   * The router shortlists readers for an open case. Until `until` only
   * they can claim it, which gives the best matches first refusal
   * without letting a case go unread.
   */
  offer(args: { router: string | Address; case_id: bigint; readers: Array<string | Address>; until: bigint }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  pause(args: { caller: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  /**
   * The facility is happy with the report: pay the reader now.
   */
  accept(args: { case_id: bigint }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  config(options?: MethodOptions): Promise<AssembledTransaction<Config>>;
  paused(options?: MethodOptions): Promise<AssembledTransaction<boolean>>;
  /**
   * The facility challenges a report inside the review window. Funds stay
   * in escrow until an arbiter rules. `reason_hash` points at the written
   * reason kept off chain.
   */
  dispute(args: { case_id: bigint; reason_hash: Uint8Array }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  /**
   * An independent specialist rules on a dispute. `reader_share_bps` is
   * how much of the price the reader earned: 10_000 pays them in full,
   * 0 refunds the facility in full, anything between splits. The fee is
   * only taken on the reader's part.
   */
  resolve(args: { arbiter: string | Address; case_id: bigint; reader_share_bps: number }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  set_fee(args: { caller: string | Address; fee_bps: number }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  unpause(args: { caller: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  upgrade(args: { new_wasm_hash: Uint8Array; operator: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  /**
   * Crate version of the deployed code, for the indexer and the UI.
   */
  version(options?: MethodOptions): Promise<AssembledTransaction<string>>;
  /**
   * Anyone can pay out a report the facility left unanswered past the
   * review window. The keeper agent does this so readers never chase
   * payment.
   */
  finalize(args: { case_id: bigint }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  get_case(args: { case_id: bigint }, options?: MethodOptions): Promise<AssembledTransaction<Case | null>>;
  /**
   * Returns `Some(index)` if the account has the specified role,
   * where `index` is the position of the account for that role,
   * and can be used to query [`AccessControl::get_role_member()`].
   * Returns `None` if the account does not have the specified role.
   *
   * # Arguments
   *
   * * `e` - Access to Soroban environment.
   * * `account` - The account to check.
   * * `role` - The role to check for.
   */
  has_role(args: { account: string | Address; role: string }, options?: MethodOptions): Promise<AssembledTransaction<number | null>>;
  /**
   * Returns the admin account.
   *
   * # Arguments
   *
   * * `e` - Access to Soroban environment.
   */
  get_admin(options?: MethodOptions): Promise<AssembledTransaction<string | null>>;
  get_offer(args: { case_id: bigint }, options?: MethodOptions): Promise<AssembledTransaction<Offer | null>>;
  /**
   * A verified facility opens a case and escrows `price`. Readers have
   * `claim_window` seconds to claim it, then `report_window` seconds to
   * report. Returns the new case id.
   */
  open_case(args: { facility: string | Address; modality: number; jurisdiction: string; urgency: Urgency; price: bigint; study_hash: Uint8Array; claim_window: bigint; report_window: bigint }, options?: MethodOptions): Promise<AssembledTransaction<bigint>>;
  case_count(options?: MethodOptions): Promise<AssembledTransaction<bigint>>;
  /**
   * Grants a role to an account.
   *
   * # Arguments
   *
   * * `e` - Access to Soroban environment.
   * * `account` - The account to grant the role to.
   * * `role` - The role to grant.
   * * `caller` - The address of the caller, must be the admin or have the
   * `RoleAdmin` for the `role`.
   *
   * # Errors
   *
   * * [`AccessControlError::Unauthorized`] - If the caller does not have
   * enough privileges.
   * * [`AccessControlError::MaxRolesExceeded`] - If adding a new role would
   * exceed the maximum allowed number of roles.
   *
   * # Events
   *
   * * topics - `["role_granted", role: Symbol, account: Address]`
   * * data - `[caller: Address]`
   */
  grant_role(args: { account: string | Address; role: string; caller: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  /**
   * The facility withdraws a case nobody has claimed yet and gets the
   * full price back. Works while paused.
   */
  cancel_case(args: { case_id: bigint }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  /**
   * Anyone can refund a case nobody claimed before its claim deadline.
   */
  expire_open(args: { case_id: bigint }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  /**
   * Revokes a role from an account.
   * To revoke the caller's own role, use
   * [`AccessControl::renounce_role()`] instead.
   *
   * # Arguments
   *
   * * `e` - Access to Soroban environment.
   * * `account` - The account to revoke the role from.
   * * `role` - The role to revoke.
   * * `caller` - The address of the caller, must be the admin or has the
   * `RoleAdmin` for the `role`.
   *
   * # Errors
   *
   * * [`AccessControlError::Unauthorized`] - If the `caller` does not have
   * enough privileges.
   * * [`AccessControlError::RoleNotHeld`] - If the `account` doesn't have
   * the role.
   * * [`AccessControlError::RoleIsEmpty`] - If the role has no members.
   *
   * # Events
   *
   * * topics - `["role_revoked", role: Symbol, account: Address]`
   * * data - `[caller: Address]`
   */
  revoke_role(args: { account: string | Address; role: string; caller: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  /**
   * Anyone can release a claim whose reader missed the report deadline.
   * The case goes back to `Open` with a fresh claim window (the facility
   * can still cancel it) and the lapse counts against the reader.
   */
  expire_claim(args: { case_id: bigint }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  set_treasury(args: { caller: string | Address; treasury: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  /**
   * Allows an account to renounce a role assigned to itself.
   * Users can only renounce roles for their own account.
   *
   * # Arguments
   *
   * * `e` - Access to Soroban environment.
   * * `role` - The role to renounce.
   * * `caller` - The address of the caller, must be the account that has the
   * role.
   *
   * # Errors
   *
   * * [`AccessControlError::RoleNotHeld`] - If the `caller` doesn't have the
   * role.
   * * [`AccessControlError::RoleIsEmpty`] - If the role has no members.
   *
   * # Events
   *
   * * topics - `["role_revoked", role: Symbol, account: Address]`
   * * data - `[caller: Address]`
   */
  renounce_role(args: { role: string; caller: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  set_min_price(args: { caller: string | Address; min_price: bigint }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  /**
   * The reader hands in the signed report (stored off chain, encrypted to
   * the facility). The facility then has the review window to accept or
   * dispute.
   */
  submit_report(args: { case_id: bigint; report_hash: Uint8Array }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  /**
   * Returns the admin role for a specific role.
   * If no admin role is explicitly set, returns `None`.
   *
   * # Arguments
   *
   * * `e` - Access to Soroban environment.
   * * `role` - The role to query the admin role for.
   */
  get_role_admin(args: { role: string }, options?: MethodOptions): Promise<AssembledTransaction<string | null>>;
  /**
   * Allows the current admin to renounce their role, making the contract
   * permanently admin-less. This is useful for decentralization purposes
   * or when the admin role is no longer needed. Once the admin is
   * renounced, it cannot be reinstated.
   *
   * # Arguments
   *
   * * `e` - Access to Soroban environment.
   *
   * # Errors
   *
   * * [`AccessControlError::AdminNotSet`] - If no admin account is set.
   *
   * # Events
   *
   * * topics - `["admin_renounced", admin: Address]`
   * * data - `[]`
   *
   * # Notes
   *
   * * Authorization for the current admin is required.
   */
  renounce_admin(options?: MethodOptions): Promise<AssembledTransaction<void>>;
  /**
   * Sets `admin_role` as the admin role of `role`.
   *
   * # Arguments
   *
   * * `e` - Access to Soroban environment.
   * * `role` - The role to set the admin for.
   * * `admin_role` - The new admin role.
   *
   * # Events
   *
   * * topics - `["role_admin_changed", role: Symbol]`
   * * data - `[previous_admin_role: Symbol, new_admin_role: Symbol]`
   *
   * # Errors
   *
   * * [`AccessControlError::AdminNotSet`] - If admin account is not set.
   *
   * # Notes
   *
   * * Authorization for the current admin is required.
   */
  set_role_admin(args: { role: string; admin_role: string }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  /**
   * Returns the account at the specified index for a given role.
   *
   * A function to get all members of a role is not provided because that
   * would be unbounded. To enumerate all members of a role, use
   * [`AccessControl::get_role_member_count()`] to get the total number of
   * members and then use [`AccessControl::get_role_member()`] to retrieve
   * each member one by one.
   *
   * # Arguments
   *
   * * `e` - Access to Soroban environment.
   * * `role` - The role to query.
   * * `index` - The index of the account to retrieve.
   *
   * # Errors
   *
   * * [`AccessControlError::IndexOutOfBounds`] - If the index is out of
   * bounds for the role's member list.
   */
  get_role_member(args: { role: string; index: number }, options?: MethodOptions): Promise<AssembledTransaction<string>>;
  /**
   * Applies to reports submitted after the change.
   */
  set_review_window(args: { caller: string | Address; seconds: bigint }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  /**
   * Returns a vector containing all existing roles.
   * Defaults to empty vector if no roles exist.
   *
   * # Arguments
   *
   * * `e` - Access to Soroban environment.
   *
   * # Notes
   *
   * This function returns all roles that currently have at least one member.
   * The maximum number of roles is limited by [`MAX_ROLES`].
   */
  get_existing_roles(options?: MethodOptions): Promise<AssembledTransaction<Array<string>>>;
  /**
   * Initiates the admin role transfer.
   * Admin privileges for the current admin are not revoked until the
   * recipient accepts the transfer.
   * Overrides the previous pending transfer if there is one.
   *
   * # Arguments
   *
   * * `e` - Access to Soroban environment.
   * * `new_admin` - The account to transfer the admin privileges to.
   * * `live_until_ledger` - The ledger number at which the pending transfer
   * expires. If `live_until_ledger` is `0`, the pending transfer is
   * cancelled. `live_until_ledger` argument is implicitly bounded by the
   * maximum allowed TTL extension for a temporary storage entry and
   * specifying a higher value will cause the code to panic.
   *
   * # Errors
   *
   * * [`crate::role_transfer::RoleTransferError::NoPendingTransfer`] - If
   * trying to cancel a transfer that doesn't exist.
   * * [`crate::role_transfer::RoleTransferError::InvalidLiveUntilLedger`] -
   * If the specified ledger is in the past.
   * * [`crate::role_transfer::RoleTransferError::InvalidPendingAccount`] -
   * If the specified pending account is not the same as the provided `new`
   * address.
   *
   */
  transfer_admin_role(args: { new_admin: string | Address; live_until_ledger: number }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  /**
   * Completes the 2-step admin transfer.
   *
   * # Arguments
   *
   * * `e` - Access to Soroban environment.
   *
   * # Events
   *
   * * topics - `["admin_transfer_completed", new_admin: Address]`
   * * data - `[previous_admin: Address]`
   *
   * # Errors
   *
   * * [`crate::role_transfer::RoleTransferError::NoPendingTransfer`] - If
   * there is no pending transfer to accept.
   * * [`AccessControlError::AdminNotSet`] - If admin account is not set.
   */
  accept_admin_transfer(options?: MethodOptions): Promise<AssembledTransaction<void>>;
  /**
   * Returns the total number of accounts that have the specified role.
   * If the role does not exist, returns 0.
   *
   * # Arguments
   *
   * * `e` - Access to Soroban environment.
   * * `role` - The role to get the count for.
   */
  get_role_member_count(args: { role: string }, options?: MethodOptions): Promise<AssembledTransaction<number>>;
}

export class Client extends ContractClient {
  constructor(public readonly options: ContractClientOptions) {
    super(
      new Spec(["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", "AAAABQAAAAAAAAAAAAAAD1JlcG9ydFN1Ym1pdHRlZAAAAAABAAAAEHJlcG9ydF9zdWJtaXR0ZWQAAAAEAAAAAAAAAAdjYXNlX2lkAAAAAAYAAAABAAAAAAAAAAZyZWFkZXIAAAAAABMAAAABAAAAAAAAAAtyZXBvcnRfaGFzaAAAAAPuAAAAIAAAAAAAAAAAAAAADHJldmlld191bnRpbAAAAAYAAAAAAAAAAg==", "AAAAAQAAAH9PbmUgc3R1ZHkgc2VudCBmb3IgYSBzcGVjaWFsaXN0IHJlYWQuIFRoZSBzdHVkeSBpdHNlbGYgc3RheXMgb2ZmIGNoYWluLAplbmNyeXB0ZWQ7IHRoZSBjaGFpbiBob2xkcyBoYXNoZXMsIG1vbmV5IGFuZCBkZWFkbGluZXMuAAAAAAAAAAAEQ2FzZQAAAA4AAAA8U2Vjb25kcyByZWFkZXJzIGhhdmUgdG8gY2xhaW0sIHVzZWQgYWdhaW4gaWYgYSBjbGFpbSBsYXBzZXMuAAAADGNsYWltX3dpbmRvdwAAAAYAAAB4TWVhbmluZyBmb2xsb3dzIHRoZSBzdGF0dXM6IGNsYWltIGJ5IChPcGVuKSwgcmVwb3J0IGJ5IChDbGFpbWVkKSwKcmV2aWV3IGVuZHMgKFJlcG9ydGVkKS4gWmVybyBvbmNlIGRpc3B1dGVkIG9yIHNldHRsZWQuAAAACGRlYWRsaW5lAAAABgAAAB9PcGVucyB0aGUgY2FzZSBhbmQgcGF5cyBmb3IgaXQuAAAAAAhmYWNpbGl0eQAAABMAAABgRmVlIGluIGZvcmNlIHdoZW4gdGhlIGNhc2Ugd2FzIG9wZW5lZCwgc28gbGF0ZXIgZmVlIGNoYW5nZXMgbmV2ZXIKdG91Y2ggbW9uZXkgYWxyZWFkeSBpbiBlc2Nyb3cuAAAAB2ZlZV9icHMAAAAABAAAADRXaGVyZSB0aGUgcmVhZGVyIG11c3QgYmUgbGljZW5zZWQsIGZvciBleGFtcGxlIGBOR2AuAAAADGp1cmlzZGljdGlvbgAAABEAAAA4U2luZ2xlIG1vZGFsaXR5IGZsYWcgZnJvbSBgc2NhbmJyaWRnZV9zaGFyZWQ6Om1vZGFsaXR5YC4AAAAIbW9kYWxpdHkAAAAEAAAAAAAAAAlvcGVuZWRfYXQAAAAAAAAGAAAAH0VzY3Jvd2VkIGFtb3VudCBpbiB0b2tlbiB1bml0cy4AAAAABXByaWNlAAAAAAAACwAAAAAAAAAGcmVhZGVyAAAAAAPoAAAAEwAAAAAAAAALcmVwb3J0X2hhc2gAAAAD6AAAA+4AAAAgAAAAL1NlY29uZHMgYSByZWFkZXIgaGFzIHRvIHJlcG9ydCBvbmNlIHRoZXkgY2xhaW0uAAAAAA1yZXBvcnRfd2luZG93AAAAAAAABgAAAAAAAAAGc3RhdHVzAAAAAAfQAAAACkNhc2VTdGF0dXMAAAAAACVIYXNoIG9mIHRoZSBlbmNyeXB0ZWQgc3R1ZHkgbWFuaWZlc3QuAAAAAAAACnN0dWR5X2hhc2gAAAAAA+4AAAAgAAAAAAAAAAd1cmdlbmN5AAAAB9AAAAAHVXJnZW5jeQA=", "AAAAAQAAAHZUaGUgcm91dGVyJ3Mgc2hvcnRsaXN0IGZvciBhIGNhc2UuIFVudGlsIGB1bnRpbGAsIG9ubHkgdGhlc2UgcmVhZGVycyBjYW4KY2xhaW0gaXQ7IGFmdGVyIHRoYXQgYW55IGVsaWdpYmxlIHJlYWRlciBjYW4uAAAAAAAAAAAABU9mZmVyAAAAAAAAAgAAAAAAAAAHcmVhZGVycwAAAAPqAAAAEwAAAAAAAAAFdW50aWwAAAAAAAAG", "AAAAAQAAAAAAAAAAAAAABkNvbmZpZwAAAAAABgAAAD9QbGF0Zm9ybSBmZWUgaW4gYmFzaXMgcG9pbnRzLCB0YWtlbiBvbmx5IHdoZW4gYSByZWFkZXIgaXMgcGFpZC4AAAAAB2ZlZV9icHMAAAAABAAAADlTbWFsbGVzdCBwcmljZSBhIGNhc2UgY2FuIGJlIG9wZW5lZCB3aXRoLCBpbiB0b2tlbiB1bml0cy4AAAAAAAAJbWluX3ByaWNlAAAAAAAACwAAAC5SZWdpc3RyeSBjb250cmFjdCB1c2VkIGZvciBlbGlnaWJpbGl0eSBjaGVja3MuAAAAAAAIcmVnaXN0cnkAAAATAAAAWlNlY29uZHMgYSBmYWNpbGl0eSBoYXMgdG8gYWNjZXB0IG9yIGRpc3B1dGUgYSByZXBvcnQgYmVmb3JlIGl0IGNhbiBiZQpmaW5hbGl6ZWQgYnkgYW55b25lLgAAAAAADXJldmlld193aW5kb3cAAAAAAAAGAAAAL1BheW1lbnQgdG9rZW4sIHRoZSBVU0RDIFN0ZWxsYXIgQXNzZXQgQ29udHJhY3QuAAAAAAV0b2tlbgAAAAAAABMAAAAaUmVjZWl2ZXMgdGhlIHBsYXRmb3JtIGZlZS4AAAAAAAh0cmVhc3VyeQAAABM=", "AAAAAAAAAKFBIHJlYWRlciB0YWtlcyB0aGUgY2FzZS4gVGhleSBtdXN0IGJlIGVsaWdpYmxlIGZvciBpdHMgbW9kYWxpdHkgYW5kCmp1cmlzZGljdGlvbiByaWdodCBub3csIGFuZCBvbiB0aGUgc2hvcnRsaXN0IHdoaWxlIG9uZSBpcyBsaXZlLiBUaGUKcmVwb3J0IGNsb2NrIHN0YXJ0cyBoZXJlLgAAAAAAAAVjbGFpbQAAAAAAAAIAAAAAAAAABnJlYWRlcgAAAAAAEwAAAAAAAAAHY2FzZV9pZAAAAAAGAAAAAA==", "AAAAAAAAAKJUaGUgcm91dGVyIHNob3J0bGlzdHMgcmVhZGVycyBmb3IgYW4gb3BlbiBjYXNlLiBVbnRpbCBgdW50aWxgIG9ubHkKdGhleSBjYW4gY2xhaW0gaXQsIHdoaWNoIGdpdmVzIHRoZSBiZXN0IG1hdGNoZXMgZmlyc3QgcmVmdXNhbAp3aXRob3V0IGxldHRpbmcgYSBjYXNlIGdvIHVucmVhZC4AAAAAAAVvZmZlcgAAAAAAAAQAAAAAAAAABnJvdXRlcgAAAAAAEwAAAAAAAAAHY2FzZV9pZAAAAAAGAAAAAAAAAAdyZWFkZXJzAAAAA+oAAAATAAAAAAAAAAV1bnRpbAAAAAAAAAYAAAAA", "AAAAAAAAAAAAAAAFcGF1c2UAAAAAAAABAAAAAAAAAAZjYWxsZXIAAAAAABMAAAAA", "AAAAAAAAADpUaGUgZmFjaWxpdHkgaXMgaGFwcHkgd2l0aCB0aGUgcmVwb3J0OiBwYXkgdGhlIHJlYWRlciBub3cuAAAAAAAGYWNjZXB0AAAAAAABAAAAAAAAAAdjYXNlX2lkAAAAAAYAAAAA", "AAAAAAAAAAAAAAAGY29uZmlnAAAAAAAAAAAAAQAAB9AAAAAGQ29uZmlnAAA=", "AAAAAAAAAAAAAAAGcGF1c2VkAAAAAAAAAAAAAQAAAAE=", "AAAAAAAAAKJUaGUgZmFjaWxpdHkgY2hhbGxlbmdlcyBhIHJlcG9ydCBpbnNpZGUgdGhlIHJldmlldyB3aW5kb3cuIEZ1bmRzIHN0YXkKaW4gZXNjcm93IHVudGlsIGFuIGFyYml0ZXIgcnVsZXMuIGByZWFzb25faGFzaGAgcG9pbnRzIGF0IHRoZSB3cml0dGVuCnJlYXNvbiBrZXB0IG9mZiBjaGFpbi4AAAAAAAdkaXNwdXRlAAAAAAIAAAAAAAAAB2Nhc2VfaWQAAAAABgAAAAAAAAALcmVhc29uX2hhc2gAAAAD7gAAACAAAAAA", "AAAAAAAAAOtBbiBpbmRlcGVuZGVudCBzcGVjaWFsaXN0IHJ1bGVzIG9uIGEgZGlzcHV0ZS4gYHJlYWRlcl9zaGFyZV9icHNgIGlzCmhvdyBtdWNoIG9mIHRoZSBwcmljZSB0aGUgcmVhZGVyIGVhcm5lZDogMTBfMDAwIHBheXMgdGhlbSBpbiBmdWxsLAowIHJlZnVuZHMgdGhlIGZhY2lsaXR5IGluIGZ1bGwsIGFueXRoaW5nIGJldHdlZW4gc3BsaXRzLiBUaGUgZmVlIGlzCm9ubHkgdGFrZW4gb24gdGhlIHJlYWRlcidzIHBhcnQuAAAAAAdyZXNvbHZlAAAAAAMAAAAAAAAAB2FyYml0ZXIAAAAAEwAAAAAAAAAHY2FzZV9pZAAAAAAGAAAAAAAAABByZWFkZXJfc2hhcmVfYnBzAAAABAAAAAA=", "AAAAAAAAAAAAAAAHc2V0X2ZlZQAAAAACAAAAAAAAAAZjYWxsZXIAAAAAABMAAAAAAAAAB2ZlZV9icHMAAAAABAAAAAA=", "AAAAAAAAAAAAAAAHdW5wYXVzZQAAAAABAAAAAAAAAAZjYWxsZXIAAAAAABMAAAAA", "AAAAAAAAAAAAAAAHdXBncmFkZQAAAAACAAAAAAAAAA1uZXdfd2FzbV9oYXNoAAAAAAAD7gAAACAAAAAAAAAACG9wZXJhdG9yAAAAEwAAAAA=", "AAAAAAAAAD9DcmF0ZSB2ZXJzaW9uIG9mIHRoZSBkZXBsb3llZCBjb2RlLCBmb3IgdGhlIGluZGV4ZXIgYW5kIHRoZSBVSS4AAAAAB3ZlcnNpb24AAAAAAAAAAAEAAAAQ", "AAAAAAAAAItBbnlvbmUgY2FuIHBheSBvdXQgYSByZXBvcnQgdGhlIGZhY2lsaXR5IGxlZnQgdW5hbnN3ZXJlZCBwYXN0IHRoZQpyZXZpZXcgd2luZG93LiBUaGUga2VlcGVyIGFnZW50IGRvZXMgdGhpcyBzbyByZWFkZXJzIG5ldmVyIGNoYXNlCnBheW1lbnQuAAAAAAhmaW5hbGl6ZQAAAAEAAAAAAAAAB2Nhc2VfaWQAAAAABgAAAAA=", "AAAAAAAAAAAAAAAIZ2V0X2Nhc2UAAAABAAAAAAAAAAdjYXNlX2lkAAAAAAYAAAABAAAD6AAAB9AAAAAEQ2FzZQ==", "AAAAAAAAAXJSZXR1cm5zIGBTb21lKGluZGV4KWAgaWYgdGhlIGFjY291bnQgaGFzIHRoZSBzcGVjaWZpZWQgcm9sZSwKd2hlcmUgYGluZGV4YCBpcyB0aGUgcG9zaXRpb24gb2YgdGhlIGFjY291bnQgZm9yIHRoYXQgcm9sZSwKYW5kIGNhbiBiZSB1c2VkIHRvIHF1ZXJ5IFtgQWNjZXNzQ29udHJvbDo6Z2V0X3JvbGVfbWVtYmVyKClgXS4KUmV0dXJucyBgTm9uZWAgaWYgdGhlIGFjY291bnQgZG9lcyBub3QgaGF2ZSB0aGUgc3BlY2lmaWVkIHJvbGUuCgojIEFyZ3VtZW50cwoKKiBgZWAgLSBBY2Nlc3MgdG8gU29yb2JhbiBlbnZpcm9ubWVudC4KKiBgYWNjb3VudGAgLSBUaGUgYWNjb3VudCB0byBjaGVjay4KKiBgcm9sZWAgLSBUaGUgcm9sZSB0byBjaGVjayBmb3IuAAAAAAAIaGFzX3JvbGUAAAACAAAAAAAAAAdhY2NvdW50AAAAABMAAAAAAAAABHJvbGUAAAARAAAAAQAAA+gAAAAE", "AAAAAAAAAE9SZXR1cm5zIHRoZSBhZG1pbiBhY2NvdW50LgoKIyBBcmd1bWVudHMKCiogYGVgIC0gQWNjZXNzIHRvIFNvcm9iYW4gZW52aXJvbm1lbnQuAAAAAAlnZXRfYWRtaW4AAAAAAAAAAAAAAQAAA+gAAAAT", "AAAAAAAAAAAAAAAJZ2V0X29mZmVyAAAAAAAAAQAAAAAAAAAHY2FzZV9pZAAAAAAGAAAAAQAAA+gAAAfQAAAABU9mZmVyAAAA", "AAAAAAAAAKdBIHZlcmlmaWVkIGZhY2lsaXR5IG9wZW5zIGEgY2FzZSBhbmQgZXNjcm93cyBgcHJpY2VgLiBSZWFkZXJzIGhhdmUKYGNsYWltX3dpbmRvd2Agc2Vjb25kcyB0byBjbGFpbSBpdCwgdGhlbiBgcmVwb3J0X3dpbmRvd2Agc2Vjb25kcyB0bwpyZXBvcnQuIFJldHVybnMgdGhlIG5ldyBjYXNlIGlkLgAAAAAJb3Blbl9jYXNlAAAAAAAACAAAAAAAAAAIZmFjaWxpdHkAAAATAAAAAAAAAAhtb2RhbGl0eQAAAAQAAAAAAAAADGp1cmlzZGljdGlvbgAAABEAAAAAAAAAB3VyZ2VuY3kAAAAH0AAAAAdVcmdlbmN5AAAAAAAAAAAFcHJpY2UAAAAAAAALAAAAAAAAAApzdHVkeV9oYXNoAAAAAAPuAAAAIAAAAAAAAAAMY2xhaW1fd2luZG93AAAABgAAAAAAAAANcmVwb3J0X3dpbmRvdwAAAAAAAAYAAAABAAAABg==", "AAAAAAAAAAAAAAAKY2FzZV9jb3VudAAAAAAAAAAAAAEAAAAG", "AAAAAAAAAj5HcmFudHMgYSByb2xlIHRvIGFuIGFjY291bnQuCgojIEFyZ3VtZW50cwoKKiBgZWAgLSBBY2Nlc3MgdG8gU29yb2JhbiBlbnZpcm9ubWVudC4KKiBgYWNjb3VudGAgLSBUaGUgYWNjb3VudCB0byBncmFudCB0aGUgcm9sZSB0by4KKiBgcm9sZWAgLSBUaGUgcm9sZSB0byBncmFudC4KKiBgY2FsbGVyYCAtIFRoZSBhZGRyZXNzIG9mIHRoZSBjYWxsZXIsIG11c3QgYmUgdGhlIGFkbWluIG9yIGhhdmUgdGhlCmBSb2xlQWRtaW5gIGZvciB0aGUgYHJvbGVgLgoKIyBFcnJvcnMKCiogW2BBY2Nlc3NDb250cm9sRXJyb3I6OlVuYXV0aG9yaXplZGBdIC0gSWYgdGhlIGNhbGxlciBkb2VzIG5vdCBoYXZlCmVub3VnaCBwcml2aWxlZ2VzLgoqIFtgQWNjZXNzQ29udHJvbEVycm9yOjpNYXhSb2xlc0V4Y2VlZGVkYF0gLSBJZiBhZGRpbmcgYSBuZXcgcm9sZSB3b3VsZApleGNlZWQgdGhlIG1heGltdW0gYWxsb3dlZCBudW1iZXIgb2Ygcm9sZXMuCgojIEV2ZW50cwoKKiB0b3BpY3MgLSBgWyJyb2xlX2dyYW50ZWQiLCByb2xlOiBTeW1ib2wsIGFjY291bnQ6IEFkZHJlc3NdYAoqIGRhdGEgLSBgW2NhbGxlcjogQWRkcmVzc11gAAAAAAAKZ3JhbnRfcm9sZQAAAAAAAwAAAAAAAAAHYWNjb3VudAAAAAATAAAAAAAAAARyb2xlAAAAEQAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAA==", "AAAAAAAAAGZUaGUgZmFjaWxpdHkgd2l0aGRyYXdzIGEgY2FzZSBub2JvZHkgaGFzIGNsYWltZWQgeWV0IGFuZCBnZXRzIHRoZQpmdWxsIHByaWNlIGJhY2suIFdvcmtzIHdoaWxlIHBhdXNlZC4AAAAAAAtjYW5jZWxfY2FzZQAAAAABAAAAAAAAAAdjYXNlX2lkAAAAAAYAAAAA", "AAAAAAAAAEJBbnlvbmUgY2FuIHJlZnVuZCBhIGNhc2Ugbm9ib2R5IGNsYWltZWQgYmVmb3JlIGl0cyBjbGFpbSBkZWFkbGluZS4AAAAAAAtleHBpcmVfb3BlbgAAAAABAAAAAAAAAAdjYXNlX2lkAAAAAAYAAAAA", "AAAAAAAAArdSZXZva2VzIGEgcm9sZSBmcm9tIGFuIGFjY291bnQuClRvIHJldm9rZSB0aGUgY2FsbGVyJ3Mgb3duIHJvbGUsIHVzZQpbYEFjY2Vzc0NvbnRyb2w6OnJlbm91bmNlX3JvbGUoKWBdIGluc3RlYWQuCgojIEFyZ3VtZW50cwoKKiBgZWAgLSBBY2Nlc3MgdG8gU29yb2JhbiBlbnZpcm9ubWVudC4KKiBgYWNjb3VudGAgLSBUaGUgYWNjb3VudCB0byByZXZva2UgdGhlIHJvbGUgZnJvbS4KKiBgcm9sZWAgLSBUaGUgcm9sZSB0byByZXZva2UuCiogYGNhbGxlcmAgLSBUaGUgYWRkcmVzcyBvZiB0aGUgY2FsbGVyLCBtdXN0IGJlIHRoZSBhZG1pbiBvciBoYXMgdGhlCmBSb2xlQWRtaW5gIGZvciB0aGUgYHJvbGVgLgoKIyBFcnJvcnMKCiogW2BBY2Nlc3NDb250cm9sRXJyb3I6OlVuYXV0aG9yaXplZGBdIC0gSWYgdGhlIGBjYWxsZXJgIGRvZXMgbm90IGhhdmUKZW5vdWdoIHByaXZpbGVnZXMuCiogW2BBY2Nlc3NDb250cm9sRXJyb3I6OlJvbGVOb3RIZWxkYF0gLSBJZiB0aGUgYGFjY291bnRgIGRvZXNuJ3QgaGF2ZQp0aGUgcm9sZS4KKiBbYEFjY2Vzc0NvbnRyb2xFcnJvcjo6Um9sZUlzRW1wdHlgXSAtIElmIHRoZSByb2xlIGhhcyBubyBtZW1iZXJzLgoKIyBFdmVudHMKCiogdG9waWNzIC0gYFsicm9sZV9yZXZva2VkIiwgcm9sZTogU3ltYm9sLCBhY2NvdW50OiBBZGRyZXNzXWAKKiBkYXRhIC0gYFtjYWxsZXI6IEFkZHJlc3NdYAAAAAALcmV2b2tlX3JvbGUAAAAAAwAAAAAAAAAHYWNjb3VudAAAAAATAAAAAAAAAARyb2xlAAAAEQAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAA==", "AAAAAAAAAMZBbnlvbmUgY2FuIHJlbGVhc2UgYSBjbGFpbSB3aG9zZSByZWFkZXIgbWlzc2VkIHRoZSByZXBvcnQgZGVhZGxpbmUuClRoZSBjYXNlIGdvZXMgYmFjayB0byBgT3BlbmAgd2l0aCBhIGZyZXNoIGNsYWltIHdpbmRvdyAodGhlIGZhY2lsaXR5CmNhbiBzdGlsbCBjYW5jZWwgaXQpIGFuZCB0aGUgbGFwc2UgY291bnRzIGFnYWluc3QgdGhlIHJlYWRlci4AAAAAAAxleHBpcmVfY2xhaW0AAAABAAAAAAAAAAdjYXNlX2lkAAAAAAYAAAAA", "AAAAAAAAAAAAAAAMc2V0X3RyZWFzdXJ5AAAAAgAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAAAAAAh0cmVhc3VyeQAAABMAAAAA", "AAAAAAAAAAAAAAANX19jb25zdHJ1Y3RvcgAAAAAAAAIAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAGY29uZmlnAAAAAAfQAAAABkNvbmZpZwAAAAAAAA==", "AAAAAAAAAhZBbGxvd3MgYW4gYWNjb3VudCB0byByZW5vdW5jZSBhIHJvbGUgYXNzaWduZWQgdG8gaXRzZWxmLgpVc2VycyBjYW4gb25seSByZW5vdW5jZSByb2xlcyBmb3IgdGhlaXIgb3duIGFjY291bnQuCgojIEFyZ3VtZW50cwoKKiBgZWAgLSBBY2Nlc3MgdG8gU29yb2JhbiBlbnZpcm9ubWVudC4KKiBgcm9sZWAgLSBUaGUgcm9sZSB0byByZW5vdW5jZS4KKiBgY2FsbGVyYCAtIFRoZSBhZGRyZXNzIG9mIHRoZSBjYWxsZXIsIG11c3QgYmUgdGhlIGFjY291bnQgdGhhdCBoYXMgdGhlCnJvbGUuCgojIEVycm9ycwoKKiBbYEFjY2Vzc0NvbnRyb2xFcnJvcjo6Um9sZU5vdEhlbGRgXSAtIElmIHRoZSBgY2FsbGVyYCBkb2Vzbid0IGhhdmUgdGhlCnJvbGUuCiogW2BBY2Nlc3NDb250cm9sRXJyb3I6OlJvbGVJc0VtcHR5YF0gLSBJZiB0aGUgcm9sZSBoYXMgbm8gbWVtYmVycy4KCiMgRXZlbnRzCgoqIHRvcGljcyAtIGBbInJvbGVfcmV2b2tlZCIsIHJvbGU6IFN5bWJvbCwgYWNjb3VudDogQWRkcmVzc11gCiogZGF0YSAtIGBbY2FsbGVyOiBBZGRyZXNzXWAAAAAAAA1yZW5vdW5jZV9yb2xlAAAAAAAAAgAAAAAAAAAEcm9sZQAAABEAAAAAAAAABmNhbGxlcgAAAAAAEwAAAAA=", "AAAAAAAAAAAAAAANc2V0X21pbl9wcmljZQAAAAAAAAIAAAAAAAAABmNhbGxlcgAAAAAAEwAAAAAAAAAJbWluX3ByaWNlAAAAAAAACwAAAAA=", "AAAAAAAAAJJUaGUgcmVhZGVyIGhhbmRzIGluIHRoZSBzaWduZWQgcmVwb3J0IChzdG9yZWQgb2ZmIGNoYWluLCBlbmNyeXB0ZWQgdG8KdGhlIGZhY2lsaXR5KS4gVGhlIGZhY2lsaXR5IHRoZW4gaGFzIHRoZSByZXZpZXcgd2luZG93IHRvIGFjY2VwdCBvcgpkaXNwdXRlLgAAAAAADXN1Ym1pdF9yZXBvcnQAAAAAAAACAAAAAAAAAAdjYXNlX2lkAAAAAAYAAAAAAAAAC3JlcG9ydF9oYXNoAAAAA+4AAAAgAAAAAA==", "AAAAAAAAAMVSZXR1cm5zIHRoZSBhZG1pbiByb2xlIGZvciBhIHNwZWNpZmljIHJvbGUuCklmIG5vIGFkbWluIHJvbGUgaXMgZXhwbGljaXRseSBzZXQsIHJldHVybnMgYE5vbmVgLgoKIyBBcmd1bWVudHMKCiogYGVgIC0gQWNjZXNzIHRvIFNvcm9iYW4gZW52aXJvbm1lbnQuCiogYHJvbGVgIC0gVGhlIHJvbGUgdG8gcXVlcnkgdGhlIGFkbWluIHJvbGUgZm9yLgAAAAAAAA5nZXRfcm9sZV9hZG1pbgAAAAAAAQAAAAAAAAAEcm9sZQAAABEAAAABAAAD6AAAABE=", "AAAAAAAAAfZBbGxvd3MgdGhlIGN1cnJlbnQgYWRtaW4gdG8gcmVub3VuY2UgdGhlaXIgcm9sZSwgbWFraW5nIHRoZSBjb250cmFjdApwZXJtYW5lbnRseSBhZG1pbi1sZXNzLiBUaGlzIGlzIHVzZWZ1bCBmb3IgZGVjZW50cmFsaXphdGlvbiBwdXJwb3NlcwpvciB3aGVuIHRoZSBhZG1pbiByb2xlIGlzIG5vIGxvbmdlciBuZWVkZWQuIE9uY2UgdGhlIGFkbWluIGlzCnJlbm91bmNlZCwgaXQgY2Fubm90IGJlIHJlaW5zdGF0ZWQuCgojIEFyZ3VtZW50cwoKKiBgZWAgLSBBY2Nlc3MgdG8gU29yb2JhbiBlbnZpcm9ubWVudC4KCiMgRXJyb3JzCgoqIFtgQWNjZXNzQ29udHJvbEVycm9yOjpBZG1pbk5vdFNldGBdIC0gSWYgbm8gYWRtaW4gYWNjb3VudCBpcyBzZXQuCgojIEV2ZW50cwoKKiB0b3BpY3MgLSBgWyJhZG1pbl9yZW5vdW5jZWQiLCBhZG1pbjogQWRkcmVzc11gCiogZGF0YSAtIGBbXWAKCiMgTm90ZXMKCiogQXV0aG9yaXphdGlvbiBmb3IgdGhlIGN1cnJlbnQgYWRtaW4gaXMgcmVxdWlyZWQuAAAAAAAOcmVub3VuY2VfYWRtaW4AAAAAAAAAAAAA", "AAAAAAAAAb1TZXRzIGBhZG1pbl9yb2xlYCBhcyB0aGUgYWRtaW4gcm9sZSBvZiBgcm9sZWAuCgojIEFyZ3VtZW50cwoKKiBgZWAgLSBBY2Nlc3MgdG8gU29yb2JhbiBlbnZpcm9ubWVudC4KKiBgcm9sZWAgLSBUaGUgcm9sZSB0byBzZXQgdGhlIGFkbWluIGZvci4KKiBgYWRtaW5fcm9sZWAgLSBUaGUgbmV3IGFkbWluIHJvbGUuCgojIEV2ZW50cwoKKiB0b3BpY3MgLSBgWyJyb2xlX2FkbWluX2NoYW5nZWQiLCByb2xlOiBTeW1ib2xdYAoqIGRhdGEgLSBgW3ByZXZpb3VzX2FkbWluX3JvbGU6IFN5bWJvbCwgbmV3X2FkbWluX3JvbGU6IFN5bWJvbF1gCgojIEVycm9ycwoKKiBbYEFjY2Vzc0NvbnRyb2xFcnJvcjo6QWRtaW5Ob3RTZXRgXSAtIElmIGFkbWluIGFjY291bnQgaXMgbm90IHNldC4KCiMgTm90ZXMKCiogQXV0aG9yaXphdGlvbiBmb3IgdGhlIGN1cnJlbnQgYWRtaW4gaXMgcmVxdWlyZWQuAAAAAAAADnNldF9yb2xlX2FkbWluAAAAAAACAAAAAAAAAARyb2xlAAAAEQAAAAAAAAAKYWRtaW5fcm9sZQAAAAAAEQAAAAA=", "AAAAAAAAAllSZXR1cm5zIHRoZSBhY2NvdW50IGF0IHRoZSBzcGVjaWZpZWQgaW5kZXggZm9yIGEgZ2l2ZW4gcm9sZS4KCkEgZnVuY3Rpb24gdG8gZ2V0IGFsbCBtZW1iZXJzIG9mIGEgcm9sZSBpcyBub3QgcHJvdmlkZWQgYmVjYXVzZSB0aGF0CndvdWxkIGJlIHVuYm91bmRlZC4gVG8gZW51bWVyYXRlIGFsbCBtZW1iZXJzIG9mIGEgcm9sZSwgdXNlCltgQWNjZXNzQ29udHJvbDo6Z2V0X3JvbGVfbWVtYmVyX2NvdW50KClgXSB0byBnZXQgdGhlIHRvdGFsIG51bWJlciBvZgptZW1iZXJzIGFuZCB0aGVuIHVzZSBbYEFjY2Vzc0NvbnRyb2w6OmdldF9yb2xlX21lbWJlcigpYF0gdG8gcmV0cmlldmUKZWFjaCBtZW1iZXIgb25lIGJ5IG9uZS4KCiMgQXJndW1lbnRzCgoqIGBlYCAtIEFjY2VzcyB0byBTb3JvYmFuIGVudmlyb25tZW50LgoqIGByb2xlYCAtIFRoZSByb2xlIHRvIHF1ZXJ5LgoqIGBpbmRleGAgLSBUaGUgaW5kZXggb2YgdGhlIGFjY291bnQgdG8gcmV0cmlldmUuCgojIEVycm9ycwoKKiBbYEFjY2Vzc0NvbnRyb2xFcnJvcjo6SW5kZXhPdXRPZkJvdW5kc2BdIC0gSWYgdGhlIGluZGV4IGlzIG91dCBvZgpib3VuZHMgZm9yIHRoZSByb2xlJ3MgbWVtYmVyIGxpc3QuAAAAAAAAD2dldF9yb2xlX21lbWJlcgAAAAACAAAAAAAAAARyb2xlAAAAEQAAAAAAAAAFaW5kZXgAAAAAAAAEAAAAAQAAABM=", "AAAAAAAAAC5BcHBsaWVzIHRvIHJlcG9ydHMgc3VibWl0dGVkIGFmdGVyIHRoZSBjaGFuZ2UuAAAAAAARc2V0X3Jldmlld193aW5kb3cAAAAAAAACAAAAAAAAAAZjYWxsZXIAAAAAABMAAAAAAAAAB3NlY29uZHMAAAAABgAAAAA=", "AAAAAAAAARxSZXR1cm5zIGEgdmVjdG9yIGNvbnRhaW5pbmcgYWxsIGV4aXN0aW5nIHJvbGVzLgpEZWZhdWx0cyB0byBlbXB0eSB2ZWN0b3IgaWYgbm8gcm9sZXMgZXhpc3QuCgojIEFyZ3VtZW50cwoKKiBgZWAgLSBBY2Nlc3MgdG8gU29yb2JhbiBlbnZpcm9ubWVudC4KCiMgTm90ZXMKClRoaXMgZnVuY3Rpb24gcmV0dXJucyBhbGwgcm9sZXMgdGhhdCBjdXJyZW50bHkgaGF2ZSBhdCBsZWFzdCBvbmUgbWVtYmVyLgpUaGUgbWF4aW11bSBudW1iZXIgb2Ygcm9sZXMgaXMgbGltaXRlZCBieSBbYE1BWF9ST0xFU2BdLgAAABJnZXRfZXhpc3Rpbmdfcm9sZXMAAAAAAAAAAAABAAAD6gAAABE=", "AAAAAAAABABJbml0aWF0ZXMgdGhlIGFkbWluIHJvbGUgdHJhbnNmZXIuCkFkbWluIHByaXZpbGVnZXMgZm9yIHRoZSBjdXJyZW50IGFkbWluIGFyZSBub3QgcmV2b2tlZCB1bnRpbCB0aGUKcmVjaXBpZW50IGFjY2VwdHMgdGhlIHRyYW5zZmVyLgpPdmVycmlkZXMgdGhlIHByZXZpb3VzIHBlbmRpbmcgdHJhbnNmZXIgaWYgdGhlcmUgaXMgb25lLgoKIyBBcmd1bWVudHMKCiogYGVgIC0gQWNjZXNzIHRvIFNvcm9iYW4gZW52aXJvbm1lbnQuCiogYG5ld19hZG1pbmAgLSBUaGUgYWNjb3VudCB0byB0cmFuc2ZlciB0aGUgYWRtaW4gcHJpdmlsZWdlcyB0by4KKiBgbGl2ZV91bnRpbF9sZWRnZXJgIC0gVGhlIGxlZGdlciBudW1iZXIgYXQgd2hpY2ggdGhlIHBlbmRpbmcgdHJhbnNmZXIKZXhwaXJlcy4gSWYgYGxpdmVfdW50aWxfbGVkZ2VyYCBpcyBgMGAsIHRoZSBwZW5kaW5nIHRyYW5zZmVyIGlzCmNhbmNlbGxlZC4gYGxpdmVfdW50aWxfbGVkZ2VyYCBhcmd1bWVudCBpcyBpbXBsaWNpdGx5IGJvdW5kZWQgYnkgdGhlCm1heGltdW0gYWxsb3dlZCBUVEwgZXh0ZW5zaW9uIGZvciBhIHRlbXBvcmFyeSBzdG9yYWdlIGVudHJ5IGFuZApzcGVjaWZ5aW5nIGEgaGlnaGVyIHZhbHVlIHdpbGwgY2F1c2UgdGhlIGNvZGUgdG8gcGFuaWMuCgojIEVycm9ycwoKKiBbYGNyYXRlOjpyb2xlX3RyYW5zZmVyOjpSb2xlVHJhbnNmZXJFcnJvcjo6Tm9QZW5kaW5nVHJhbnNmZXJgXSAtIElmCnRyeWluZyB0byBjYW5jZWwgYSB0cmFuc2ZlciB0aGF0IGRvZXNuJ3QgZXhpc3QuCiogW2BjcmF0ZTo6cm9sZV90cmFuc2Zlcjo6Um9sZVRyYW5zZmVyRXJyb3I6OkludmFsaWRMaXZlVW50aWxMZWRnZXJgXSAtCklmIHRoZSBzcGVjaWZpZWQgbGVkZ2VyIGlzIGluIHRoZSBwYXN0LgoqIFtgY3JhdGU6OnJvbGVfdHJhbnNmZXI6OlJvbGVUcmFuc2ZlckVycm9yOjpJbnZhbGlkUGVuZGluZ0FjY291bnRgXSAtCklmIHRoZSBzcGVjaWZpZWQgcGVuZGluZyBhY2NvdW50IGlzIG5vdCB0aGUgc2FtZSBhcyB0aGUgcHJvdmlkZWQgYG5ld2AKYWRkcmVzcy4KAAAAE3RyYW5zZmVyX2FkbWluX3JvbGUAAAAAAgAAAAAAAAAJbmV3X2FkbWluAAAAAAAAEwAAAAAAAAARbGl2ZV91bnRpbF9sZWRnZXIAAAAAAAAEAAAAAA==", "AAAAAAAAAYVDb21wbGV0ZXMgdGhlIDItc3RlcCBhZG1pbiB0cmFuc2Zlci4KCiMgQXJndW1lbnRzCgoqIGBlYCAtIEFjY2VzcyB0byBTb3JvYmFuIGVudmlyb25tZW50LgoKIyBFdmVudHMKCiogdG9waWNzIC0gYFsiYWRtaW5fdHJhbnNmZXJfY29tcGxldGVkIiwgbmV3X2FkbWluOiBBZGRyZXNzXWAKKiBkYXRhIC0gYFtwcmV2aW91c19hZG1pbjogQWRkcmVzc11gCgojIEVycm9ycwoKKiBbYGNyYXRlOjpyb2xlX3RyYW5zZmVyOjpSb2xlVHJhbnNmZXJFcnJvcjo6Tm9QZW5kaW5nVHJhbnNmZXJgXSAtIElmCnRoZXJlIGlzIG5vIHBlbmRpbmcgdHJhbnNmZXIgdG8gYWNjZXB0LgoqIFtgQWNjZXNzQ29udHJvbEVycm9yOjpBZG1pbk5vdFNldGBdIC0gSWYgYWRtaW4gYWNjb3VudCBpcyBub3Qgc2V0LgAAAAAAABVhY2NlcHRfYWRtaW5fdHJhbnNmZXIAAAAAAAAAAAAAAA==", "AAAAAAAAAMhSZXR1cm5zIHRoZSB0b3RhbCBudW1iZXIgb2YgYWNjb3VudHMgdGhhdCBoYXZlIHRoZSBzcGVjaWZpZWQgcm9sZS4KSWYgdGhlIHJvbGUgZG9lcyBub3QgZXhpc3QsIHJldHVybnMgMC4KCiMgQXJndW1lbnRzCgoqIGBlYCAtIEFjY2VzcyB0byBTb3JvYmFuIGVudmlyb25tZW50LgoqIGByb2xlYCAtIFRoZSByb2xlIHRvIGdldCB0aGUgY291bnQgZm9yLgAAABVnZXRfcm9sZV9tZW1iZXJfY291bnQAAAAAAAABAAAAAAAAAARyb2xlAAAAEQAAAAEAAAAE", "AAAAAgAAAAAAAAAAAAAAB1VyZ2VuY3kAAAAAAwAAAAAAAAAAAAAAB1JvdXRpbmUAAAAAAAAAAAAAAAAGVXJnZW50AAAAAAAAAAAAAAAAAARTdGF0", "AAAAAgAAAAAAAAAAAAAACkNhc2VTdGF0dXMAAAAAAAcAAAAAAAAAAAAAAARPcGVuAAAAAAAAAAAAAAAHQ2xhaW1lZAAAAAAAAAAAAAAAAAhSZXBvcnRlZAAAAAAAAAAAAAAACERpc3B1dGVkAAAAAAAAAAAAAAAEUGFpZAAAAAAAAAAAAAAACFJlZnVuZGVkAAAAAAAAAAAAAAAFU3BsaXQAAAA=", "AAAABAAAAAAAAAAAAAAAEVJvbGVUcmFuc2ZlckVycm9yAAAAAAAABAAAAAAAAAARTm9QZW5kaW5nVHJhbnNmZXIAAAAAAAiYAAAAAAAAABZJbnZhbGlkTGl2ZVVudGlsTGVkZ2VyAAAAAAiZAAAAAAAAABVJbnZhbGlkUGVuZGluZ0FjY291bnQAAAAAAAiaAAAAAAAAAA9UcmFuc2ZlckV4cGlyZWQAAAAImw==", "AAAABQAAACVFdmVudCBlbWl0dGVkIHdoZW4gYSByb2xlIGlzIGdyYW50ZWQuAAAAAAAAAAAAAAtSb2xlR3JhbnRlZAAAAAABAAAADHJvbGVfZ3JhbnRlZAAAAAMAAAAAAAAABHJvbGUAAAARAAAAAQAAAAAAAAAHYWNjb3VudAAAAAATAAAAAQAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAAAAAAI=", "AAAABQAAACVFdmVudCBlbWl0dGVkIHdoZW4gYSByb2xlIGlzIHJldm9rZWQuAAAAAAAAAAAAAAtSb2xlUmV2b2tlZAAAAAABAAAADHJvbGVfcmV2b2tlZAAAAAMAAAAAAAAABHJvbGUAAAARAAAAAQAAAAAAAAAHYWNjb3VudAAAAAATAAAAAQAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAAAAAAI=", "AAAABQAAAC9FdmVudCBlbWl0dGVkIHdoZW4gdGhlIGFkbWluIHJvbGUgaXMgcmVub3VuY2VkLgAAAAAAAAAADkFkbWluUmVub3VuY2VkAAAAAAABAAAAD2FkbWluX3Jlbm91bmNlZAAAAAABAAAAAAAAAAVhZG1pbgAAAAAAABMAAAABAAAAAg==", "AAAABQAAACtFdmVudCBlbWl0dGVkIHdoZW4gYSByb2xlIGFkbWluIGlzIGNoYW5nZWQuAAAAAAAAAAAQUm9sZUFkbWluQ2hhbmdlZAAAAAEAAAAScm9sZV9hZG1pbl9jaGFuZ2VkAAAAAAADAAAAAAAAAARyb2xlAAAAEQAAAAEAAAAAAAAAE3ByZXZpb3VzX2FkbWluX3JvbGUAAAAAEQAAAAAAAAAAAAAADm5ld19hZG1pbl9yb2xlAAAAAAARAAAAAAAAAAI=", "AAAABAAAAAAAAAAAAAAAEkFjY2Vzc0NvbnRyb2xFcnJvcgAAAAAACwAAAAAAAAAMVW5hdXRob3JpemVkAAAH0AAAAAAAAAALQWRtaW5Ob3RTZXQAAAAH0QAAAAAAAAAQSW5kZXhPdXRPZkJvdW5kcwAAB9IAAAAAAAAAEUFkbWluUm9sZU5vdEZvdW5kAAAAAAAH0wAAAAAAAAASUm9sZUNvdW50SXNOb3RaZXJvAAAAAAfUAAAAAAAAAAxSb2xlTm90Rm91bmQAAAfVAAAAAAAAAA9BZG1pbkFscmVhZHlTZXQAAAAH1gAAAAAAAAALUm9sZU5vdEhlbGQAAAAH1wAAAAAAAAALUm9sZUlzRW1wdHkAAAAH2AAAAAAAAAASVHJhbnNmZXJJblByb2dyZXNzAAAAAAfZAAAAAAAAABBNYXhSb2xlc0V4Y2VlZGVkAAAH2g==", "AAAABQAAADJFdmVudCBlbWl0dGVkIHdoZW4gYW4gYWRtaW4gdHJhbnNmZXIgaXMgY29tcGxldGVkLgAAAAAAAAAAABZBZG1pblRyYW5zZmVyQ29tcGxldGVkAAAAAAABAAAAGGFkbWluX3RyYW5zZmVyX2NvbXBsZXRlZAAAAAIAAAAAAAAACW5ld19hZG1pbgAAAAAAABMAAAABAAAAAAAAAA5wcmV2aW91c19hZG1pbgAAAAAAEwAAAAAAAAAC", "AAAABQAAADJFdmVudCBlbWl0dGVkIHdoZW4gYW4gYWRtaW4gdHJhbnNmZXIgaXMgaW5pdGlhdGVkLgAAAAAAAAAAABZBZG1pblRyYW5zZmVySW5pdGlhdGVkAAAAAAABAAAAGGFkbWluX3RyYW5zZmVyX2luaXRpYXRlZAAAAAMAAAAAAAAADWN1cnJlbnRfYWRtaW4AAAAAAAATAAAAAQAAAAAAAAAJbmV3X2FkbWluAAAAAAAAEwAAAAAAAAAAAAAAEWxpdmVfdW50aWxfbGVkZ2VyAAAAAAAABAAAAAAAAAAC", "AAAABQAAACpFdmVudCBlbWl0dGVkIHdoZW4gdGhlIGNvbnRyYWN0IGlzIHBhdXNlZC4AAAAAAAAAAAAGUGF1c2VkAAAAAAABAAAABnBhdXNlZAAAAAAAAAAAAAI=", "AAAABQAAACxFdmVudCBlbWl0dGVkIHdoZW4gdGhlIGNvbnRyYWN0IGlzIHVucGF1c2VkLgAAAAAAAAAIVW5wYXVzZWQAAAABAAAACHVucGF1c2VkAAAAAAAAAAI=", "AAAABAAAAAAAAAAAAAAADVBhdXNhYmxlRXJyb3IAAAAAAAACAAAANFRoZSBvcGVyYXRpb24gZmFpbGVkIGJlY2F1c2UgdGhlIGNvbnRyYWN0IGlzIHBhdXNlZC4AAAANRW5mb3JjZWRQYXVzZQAAAAAAA+gAAAA4VGhlIG9wZXJhdGlvbiBmYWlsZWQgYmVjYXVzZSB0aGUgY29udHJhY3QgaXMgbm90IHBhdXNlZC4AAAANRXhwZWN0ZWRQYXVzZQAAAAAAA+k="]),
      options
    );
  }

   static deploy<T = Client>(args: { admin: string | Address; config: Config }, options: MethodOptions & Omit<ContractClientOptions, 'contractId'> & { salt?: Uint8Array; address?: string; } & ({ wasmHash: Uint8Array | string; format?: "hex" | "base64"; externalRef?: never; } | { externalRef: ExternalExecutableRef; wasmHash?: never; format?: never; })): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy(args, options);
  }
  public readonly fromJson = {
    claim : this.txFromJson<void>,  offer : this.txFromJson<void>,  pause : this.txFromJson<void>,  accept : this.txFromJson<void>,  config : this.txFromJson<Config>,  paused : this.txFromJson<boolean>,  dispute : this.txFromJson<void>,  resolve : this.txFromJson<void>,  set_fee : this.txFromJson<void>,  unpause : this.txFromJson<void>,  upgrade : this.txFromJson<void>,  version : this.txFromJson<string>,  finalize : this.txFromJson<void>,  get_case : this.txFromJson<Case | null>,  has_role : this.txFromJson<number | null>,  get_admin : this.txFromJson<string | null>,  get_offer : this.txFromJson<Offer | null>,  open_case : this.txFromJson<bigint>,  case_count : this.txFromJson<bigint>,  grant_role : this.txFromJson<void>,  cancel_case : this.txFromJson<void>,  expire_open : this.txFromJson<void>,  revoke_role : this.txFromJson<void>,  expire_claim : this.txFromJson<void>,  set_treasury : this.txFromJson<void>,  renounce_role : this.txFromJson<void>,  set_min_price : this.txFromJson<void>,  submit_report : this.txFromJson<void>,  get_role_admin : this.txFromJson<string | null>,  renounce_admin : this.txFromJson<void>,  set_role_admin : this.txFromJson<void>,  get_role_member : this.txFromJson<string>,  set_review_window : this.txFromJson<void>,  get_existing_roles : this.txFromJson<Array<string>>,  transfer_admin_role : this.txFromJson<void>,  accept_admin_transfer : this.txFromJson<void>,  get_role_member_count : this.txFromJson<number>
  };

  /** @deprecated Use fromJson instead. */
  public readonly fromJSON = this.fromJson;

  /**
   * Parse a raw contract event (topics + data) into a typed {@link ContractEvent}.
   */
  parseEvent(topics: xdr.ScVal[] | string[], data: xdr.ScVal | string): ContractEvent | undefined {
    return this.spec.parseEvent(topics, data) as ContractEvent | undefined;
  }
  /**
   * Build a topics filter row for the "CasePaid" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  casePaidEventFilter(topicValues?: { case_id?: bigint; reader?: string | Address }): string[] {
    return this.spec.eventTopicFilter("CasePaid", topicValues);
  }
  /**
   * Build a topics filter row for the "CaseOpened" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  caseOpenedEventFilter(topicValues?: { case_id?: bigint; facility?: string | Address }): string[] {
    return this.spec.eventTopicFilter("CaseOpened", topicValues);
  }
  /**
   * Build a topics filter row for the "CaseClaimed" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  caseClaimedEventFilter(topicValues?: { case_id?: bigint; reader?: string | Address }): string[] {
    return this.spec.eventTopicFilter("CaseClaimed", topicValues);
  }
  /**
   * Build a topics filter row for the "CaseExpired" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  caseExpiredEventFilter(topicValues?: { case_id?: bigint }): string[] {
    return this.spec.eventTopicFilter("CaseExpired", topicValues);
  }
  /**
   * Build a topics filter row for the "CaseOffered" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  caseOfferedEventFilter(topicValues?: { case_id?: bigint }): string[] {
    return this.spec.eventTopicFilter("CaseOffered", topicValues);
  }
  /**
   * Build a topics filter row for the "ClaimLapsed" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  claimLapsedEventFilter(topicValues?: { case_id?: bigint; reader?: string | Address }): string[] {
    return this.spec.eventTopicFilter("ClaimLapsed", topicValues);
  }
  /**
   * Build a topics filter row for the "CaseDisputed" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  caseDisputedEventFilter(topicValues?: { case_id?: bigint }): string[] {
    return this.spec.eventTopicFilter("CaseDisputed", topicValues);
  }
  /**
   * Build a topics filter row for the "CaseCancelled" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  caseCancelledEventFilter(topicValues?: { case_id?: bigint }): string[] {
    return this.spec.eventTopicFilter("CaseCancelled", topicValues);
  }
  /**
   * Build a topics filter row for the "DisputeResolved" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  disputeResolvedEventFilter(topicValues?: { case_id?: bigint; arbiter?: string | Address }): string[] {
    return this.spec.eventTopicFilter("DisputeResolved", topicValues);
  }
  /**
   * Build a topics filter row for the "ReportSubmitted" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  reportSubmittedEventFilter(topicValues?: { case_id?: bigint; reader?: string | Address }): string[] {
    return this.spec.eventTopicFilter("ReportSubmitted", topicValues);
  }
  /**
   * Build a topics filter row for the "RoleGranted" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  roleGrantedEventFilter(topicValues?: { role?: string; account?: string | Address }): string[] {
    return this.spec.eventTopicFilter("RoleGranted", topicValues);
  }
  /**
   * Build a topics filter row for the "RoleRevoked" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  roleRevokedEventFilter(topicValues?: { role?: string; account?: string | Address }): string[] {
    return this.spec.eventTopicFilter("RoleRevoked", topicValues);
  }
  /**
   * Build a topics filter row for the "AdminRenounced" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  adminRenouncedEventFilter(topicValues?: { admin?: string | Address }): string[] {
    return this.spec.eventTopicFilter("AdminRenounced", topicValues);
  }
  /**
   * Build a topics filter row for the "RoleAdminChanged" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  roleAdminChangedEventFilter(topicValues?: { role?: string }): string[] {
    return this.spec.eventTopicFilter("RoleAdminChanged", topicValues);
  }
  /**
   * Build a topics filter row for the "AdminTransferCompleted" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  adminTransferCompletedEventFilter(topicValues?: { new_admin?: string | Address }): string[] {
    return this.spec.eventTopicFilter("AdminTransferCompleted", topicValues);
  }
  /**
   * Build a topics filter row for the "AdminTransferInitiated" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  adminTransferInitiatedEventFilter(topicValues?: { current_admin?: string | Address }): string[] {
    return this.spec.eventTopicFilter("AdminTransferInitiated", topicValues);
  }
  /**
   * Build a topics filter row for the "Paused" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  pausedEventFilter(): string[] {
    return this.spec.eventTopicFilter("Paused");
  }
  /**
   * Build a topics filter row for the "Unpaused" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  unpausedEventFilter(): string[] {
    return this.spec.eventTopicFilter("Unpaused");
  }
}
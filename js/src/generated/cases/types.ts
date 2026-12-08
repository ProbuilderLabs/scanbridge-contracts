import {Address} from '@stellar/stellar-sdk';

    /**
 * Error Enum: CasesError
 */
export const CasesError = {
  1 : { message: "Unauthorized" },
  2 : { message: "InvalidFee" },
  3 : { message: "InvalidPrice" },
  4 : { message: "InvalidWindow" },
  5 : { message: "NotFacility" },
  6 : { message: "InvalidModality" },
  7 : { message: "CaseNotFound" },
  8 : { message: "WrongStatus" },
  9 : { message: "DeadlinePassed" },
  10 : { message: "NotEligible" },
  11 : { message: "NotOffered" },
  12 : { message: "ConflictOfInterest" },
  13 : { message: "InvalidOffer" },
  14 : { message: "DeadlineNotReached" },
  15 : { message: "InvalidShare" }
}

/**
 * Event: CasePaid
 */
export interface CasePaidEvent {
  name: "CasePaid";
  data: {
    case_id: bigint;
    reader: string;
    reader_amount?: bigint;
    fee?: bigint;
  };
}

/**
 * Event: CaseOpened
 */
export interface CaseOpenedEvent {
  name: "CaseOpened";
  data: {
    case_id: bigint;
    facility: string;
    modality?: number;
    jurisdiction?: string;
    urgency?: Urgency;
    price?: bigint;
    claim_by?: bigint;
  };
}

/**
 * Event: CaseClaimed
 */
export interface CaseClaimedEvent {
  name: "CaseClaimed";
  data: {
    case_id: bigint;
    reader: string;
    report_by?: bigint;
  };
}

/**
 * Nobody claimed the case in time; the facility got its money back.
 */
export interface CaseExpiredEvent {
  name: "CaseExpired";
  data: {
    case_id: bigint;
    refund?: bigint;
  };
}

/**
 * Event: CaseOffered
 */
export interface CaseOfferedEvent {
  name: "CaseOffered";
  data: {
    case_id: bigint;
    readers?: Array<string>;
    until?: bigint;
  };
}

/**
 * The reader missed the report deadline; the case is open again.
 */
export interface ClaimLapsedEvent {
  name: "ClaimLapsed";
  data: {
    case_id: bigint;
    reader: string;
    claim_by?: bigint;
  };
}

/**
 * Event: CaseDisputed
 */
export interface CaseDisputedEvent {
  name: "CaseDisputed";
  data: {
    case_id: bigint;
    reason_hash?: Uint8Array;
  };
}

/**
 * Event: CaseCancelled
 */
export interface CaseCancelledEvent {
  name: "CaseCancelled";
  data: {
    case_id: bigint;
    refund?: bigint;
  };
}

/**
 * Event: DisputeResolved
 */
export interface DisputeResolvedEvent {
  name: "DisputeResolved";
  data: {
    case_id: bigint;
    arbiter: string;
    reader_share_bps?: number;
    reader_amount?: bigint;
    facility_refund?: bigint;
    fee?: bigint;
  };
}

/**
 * Event: ReportSubmitted
 */
export interface ReportSubmittedEvent {
  name: "ReportSubmitted";
  data: {
    case_id: bigint;
    reader: string;
    report_hash?: Uint8Array;
    review_until?: bigint;
  };
}

/**
 * One study sent for a specialist read. The study itself stays off chain,
 * encrypted; the chain holds hashes, money and deadlines.
 */
export interface Case {
  /**
   * Seconds readers have to claim, used again if a claim lapses.
   */
  claim_window: bigint;
  /**
   * Meaning follows the status: claim by (Open), report by (Claimed),
   * review ends (Reported). Zero once disputed or settled.
   */
  deadline: bigint;
  /**
   * Opens the case and pays for it.
   */
  facility: string;
  /**
   * Fee in force when the case was opened, so later fee changes never
   * touch money already in escrow.
   */
  fee_bps: number;
  /**
   * Where the reader must be licensed, for example `NG`.
   */
  jurisdiction: string;
  /**
   * Single modality flag from `scanbridge_shared::modality`.
   */
  modality: number;
  opened_at: bigint;
  /**
   * Escrowed amount in token units.
   */
  price: bigint;
  reader: string | null;
  report_hash: Uint8Array | null;
  /**
   * Seconds a reader has to report once they claim.
   */
  report_window: bigint;
  status: CaseStatus;
  /**
   * Hash of the encrypted study manifest.
   */
  study_hash: Uint8Array;
  urgency: Urgency;
}

/**
 * The router's shortlist for a case. Until `until`, only these readers can
 * claim it; after that any eligible reader can.
 */
export interface Offer {
  readers: Array<string>;
  until: bigint;
}

/**
 * Struct: Config
 */
export interface Config {
  /**
   * Platform fee in basis points, taken only when a reader is paid.
   */
  fee_bps: number;
  /**
   * Smallest price a case can be opened with, in token units.
   */
  min_price: bigint;
  /**
   * Registry contract used for eligibility checks.
   */
  registry: string;
  /**
   * Seconds a facility has to accept or dispute a report before it can be
   * finalized by anyone.
   */
  review_window: bigint;
  /**
   * Payment token, the USDC Stellar Asset Contract.
   */
  token: string;
  /**
   * Receives the platform fee.
   */
  treasury: string;
}

/**
 * Union: Urgency
 */
 export type Urgency =
  { tag: "Routine"; values: void } |
  { tag: "Urgent"; values: void } |
  { tag: "Stat"; values: void };

/**
 * Union: CaseStatus
 */
 export type CaseStatus =
  { tag: "Open"; values: void } |
  { tag: "Claimed"; values: void } |
  { tag: "Reported"; values: void } |
  { tag: "Disputed"; values: void } |
  { tag: "Paid"; values: void } |
  { tag: "Refunded"; values: void } |
  { tag: "Split"; values: void };

/**
 * Error Enum: RoleTransferError
 */
export const RoleTransferError = {
  2200 : { message: "NoPendingTransfer" },
  2201 : { message: "InvalidLiveUntilLedger" },
  2202 : { message: "InvalidPendingAccount" },
  2203 : { message: "TransferExpired" }
}

/**
 * Event emitted when a role is granted.
 */
export interface RoleGrantedEvent {
  name: "RoleGranted";
  data: {
    role: string;
    account: string;
    caller?: string;
  };
}

/**
 * Event emitted when a role is revoked.
 */
export interface RoleRevokedEvent {
  name: "RoleRevoked";
  data: {
    role: string;
    account: string;
    caller?: string;
  };
}

/**
 * Event emitted when the admin role is renounced.
 */
export interface AdminRenouncedEvent {
  name: "AdminRenounced";
  data: {
    admin: string;
  };
}

/**
 * Event emitted when a role admin is changed.
 */
export interface RoleAdminChangedEvent {
  name: "RoleAdminChanged";
  data: {
    role: string;
    previous_admin_role?: string;
    new_admin_role?: string;
  };
}

/**
 * Error Enum: AccessControlError
 */
export const AccessControlError = {
  2000 : { message: "Unauthorized" },
  2001 : { message: "AdminNotSet" },
  2002 : { message: "IndexOutOfBounds" },
  2003 : { message: "AdminRoleNotFound" },
  2004 : { message: "RoleCountIsNotZero" },
  2005 : { message: "RoleNotFound" },
  2006 : { message: "AdminAlreadySet" },
  2007 : { message: "RoleNotHeld" },
  2008 : { message: "RoleIsEmpty" },
  2009 : { message: "TransferInProgress" },
  2010 : { message: "MaxRolesExceeded" }
}

/**
 * Event emitted when an admin transfer is completed.
 */
export interface AdminTransferCompletedEvent {
  name: "AdminTransferCompleted";
  data: {
    new_admin: string;
    previous_admin?: string;
  };
}

/**
 * Event emitted when an admin transfer is initiated.
 */
export interface AdminTransferInitiatedEvent {
  name: "AdminTransferInitiated";
  data: {
    current_admin: string;
    new_admin?: string;
    live_until_ledger?: number;
  };
}

/**
 * Event emitted when the contract is paused.
 */
export interface PausedEvent {
  name: "Paused";
  data: {

  };
}

/**
 * Event emitted when the contract is unpaused.
 */
export interface UnpausedEvent {
  name: "Unpaused";
  data: {

  };
}

/**
 * Error Enum: PausableError
 */
export const PausableError = {
  /**
   * The operation failed because the contract is paused.
   */
  1000 : { message: "EnforcedPause" },
  /**
   * The operation failed because the contract is not paused.
   */
  1001 : { message: "ExpectedPause" }
}
    export type ContractEvent = CasePaidEvent | CaseOpenedEvent | CaseClaimedEvent | CaseExpiredEvent | CaseOfferedEvent | ClaimLapsedEvent | CaseDisputedEvent | CaseCancelledEvent | DisputeResolvedEvent | ReportSubmittedEvent | RoleGrantedEvent | RoleRevokedEvent | AdminRenouncedEvent | RoleAdminChangedEvent | AdminTransferCompletedEvent | AdminTransferInitiatedEvent | PausedEvent | UnpausedEvent;
    
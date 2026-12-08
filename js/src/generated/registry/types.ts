import {Address} from '@stellar/stellar-sdk';

    /**
 * Error Enum: RegistryError
 */
export const RegistryError = {
  1 : { message: "Unauthorized" },
  2 : { message: "AlreadyRegistered" },
  3 : { message: "NotRegistered" },
  4 : { message: "InvalidModalities" },
  5 : { message: "InvalidJurisdictions" },
  6 : { message: "LicenseExpired" }
}

/**
 * Event: ReaderVerified
 */
export interface ReaderVerifiedEvent {
  name: "ReaderVerified";
  data: {
    reader: string;
    verifier?: string;
    modalities?: number;
    license_expiry?: bigint;
  };
}

/**
 * Event: OutcomeRecorded
 */
export interface OutcomeRecordedEvent {
  name: "OutcomeRecorded";
  data: {
    reader: string;
    outcome?: Outcome;
  };
}

/**
 * Event: ReaderSuspended
 */
export interface ReaderSuspendedEvent {
  name: "ReaderSuspended";
  data: {
    reader: string;
    by?: string;
    reason?: string;
  };
}

/**
 * Event: FacilityVerified
 */
export interface FacilityVerifiedEvent {
  name: "FacilityVerified";
  data: {
    facility: string;
    verifier?: string;
  };
}

/**
 * Event: ReaderKeyRotated
 */
export interface ReaderKeyRotatedEvent {
  name: "ReaderKeyRotated";
  data: {
    reader: string;
  };
}

/**
 * Event: ReaderRegistered
 */
export interface ReaderRegisteredEvent {
  name: "ReaderRegistered";
  data: {
    reader: string;
  };
}

/**
 * Event: FacilitySuspended
 */
export interface FacilitySuspendedEvent {
  name: "FacilitySuspended";
  data: {
    facility: string;
    by?: string;
    reason?: string;
  };
}

/**
 * Event: FacilityRegistered
 */
export interface FacilityRegisteredEvent {
  name: "FacilityRegistered";
  data: {
    facility: string;
    country?: string;
  };
}

/**
 * Event: ReaderAvailabilityChanged
 */
export interface ReaderAvailabilityChangedEvent {
  name: "ReaderAvailabilityChanged";
  data: {
    reader: string;
    available?: boolean;
  };
}

/**
 * A specialist who reads studies.
 */
export interface Reader {
  /**
   * Whether the reader is taking new cases.
   */
  available: boolean;
  /**
   * Hash of the credential documents a verifier reviewed.
   */
  credential_hash: Uint8Array | null;
  /**
   * X25519 public key that studies are encrypted to.
   */
  enc_pubkey: Uint8Array;
  /**
   * License jurisdictions, for example `NG` or `GB`.
   */
  jurisdictions: Array<string>;
  /**
   * Unix seconds. Zero until verified.
   */
  license_expiry: bigint;
  /**
   * Modality flags the reader is verified for. Zero until verified.
   */
  modalities: number;
  /**
   * Hash of the offchain profile (name, license number, bio).
   */
  profile_hash: Uint8Array;
  registered_at: bigint;
  status: Status;
}

/**
 * Union: Status
 */
 export type Status =
  { tag: "Pending"; values: void } |
  { tag: "Active"; values: void } |
  { tag: "Suspended"; values: void };

/**
 * A hospital, diagnostic center or clinic that opens cases.
 */
export interface Facility {
  /**
   * Country code, for example `NG`. Cases default to this jurisdiction.
   */
  country: string;
  /**
   * Hash of the offchain profile (name, address, registration number).
   */
  profile_hash: Uint8Array;
  registered_at: bigint;
  status: Status;
}

/**
 * Running tally of a reader's case outcomes. The router and the UI derive
 * scores from it; the contract only counts.
 */
export interface ReaderStats {
  claim_expired: number;
  completed: number;
  disputes_lost: number;
  disputes_won: number;
}

/**
 * What happened to a reader on a case, reported by the cases contract to
 * the registry so reputation lives in one place.
 */
 export type Outcome =
  /**
   * Report accepted, or the review window passed without a dispute.
   */
  { tag: "Completed"; values: void } |
  /**
   * Claimed the case but did not report before the deadline.
   */
  { tag: "ClaimExpired"; values: void } |
  /**
   * Lost a dispute (full refund to the facility).
   */
  { tag: "DisputeLost"; values: void } |
  /**
   * Won a dispute or got a split.
   */
  { tag: "DisputeWon"; values: void };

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
    export type ContractEvent = ReaderVerifiedEvent | OutcomeRecordedEvent | ReaderSuspendedEvent | FacilityVerifiedEvent | ReaderKeyRotatedEvent | ReaderRegisteredEvent | FacilitySuspendedEvent | FacilityRegisteredEvent | ReaderAvailabilityChangedEvent | RoleGrantedEvent | RoleRevokedEvent | AdminRenouncedEvent | RoleAdminChangedEvent | AdminTransferCompletedEvent | AdminTransferInitiatedEvent | PausedEvent | UnpausedEvent;
    
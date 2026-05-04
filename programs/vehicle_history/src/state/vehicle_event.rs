use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq)]
pub enum EventTypeKind {
    Inspection,
    MileageReading,
    Accident,
    InsuranceClaim,
    Repair,
    OwnershipTransfer,
    Theft,
    Import,
    Leasing,
}

#[account]
pub struct VehicleEvent {
    pub vin: String,
    pub event_kind: EventTypeKind,
    pub authority: Pubkey,
    pub timestamp: i64,
    pub mileage: Option<u64>,
    pub data_hash: [u8; 32],        // SHA-256 of full event JSON stored off-chain
    pub arweave_tx_id: Option<String>,
    pub event_index: u32,
    pub bump: u8,
}

impl VehicleEvent {
    pub const MAX_ARWEAVE_TX_LEN: usize = 64;

    pub const SPACE: usize = 8
        + (4 + 17)                              // vin
        + 1                                     // event_kind
        + 32                                    // authority
        + 8                                     // timestamp
        + (1 + 8)                               // Option<u64>
        + 32                                    // data_hash
        + (1 + 4 + Self::MAX_ARWEAVE_TX_LEN)   // Option<String>
        + 4                                     // event_index
        + 1;                                    // bump
}

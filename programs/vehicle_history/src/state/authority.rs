use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq)]
pub enum AuthorityType {
    Manufacturer,
    Police,
    Inspection,
    Registration,
    Insurer,
    Customs,
    Oem,
    Dealer,
    LeasingCompany,
    Telematics,
}

#[account]
pub struct Authority {
    pub wallet: Pubkey,
    pub authority_type: AuthorityType,
    pub country: String,
    pub name: String,
    pub active: bool,
    pub events_written: u32,
    pub registered_at: i64,
    pub bump: u8,
}

impl Authority {
    pub const MAX_COUNTRY_LEN: usize = 32;
    pub const MAX_NAME_LEN: usize = 64;

    pub const SPACE: usize = 8
        + 32                               // wallet
        + 1                                // authority_type
        + (4 + Self::MAX_COUNTRY_LEN)      // country
        + (4 + Self::MAX_NAME_LEN)         // name
        + 1                                // active
        + 4                                // events_written
        + 8                                // registered_at
        + 1;                               // bump
}
